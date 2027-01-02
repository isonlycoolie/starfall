#!/bin/bash
# Makes the place where builds are kept, and lets this repository's workflow put them there without any stored key.
# Run by a person who is signed in: AWS_PROFILE=starfall bash scripts/storage.sh. Running it again changes nothing.
set -euo pipefail
export AWS_PAGER=""
repo=$(gh repo view --json nameWithOwner -q .nameWithOwner)
region=$(aws configure get region)
account=$(aws sts get-caller-identity --query Account --output text)
bucket="starfall-builds-$account"
role=starfall-builds
issuer=token.actions.githubusercontent.com
provider="arn:aws:iam::$account:oidc-provider/$issuer"
# Names can be given up and taken by others. With the numbers in it, this is only ever our repository.
us=$(gh api "repos/$repo/actions/oidc/customization/sub" -q .sub_claim_prefix)
[[ "$us" == repo:*@*/*@* ]] || { echo "GitHub does not name this repository by its number"; exit 1; }

echo "== $bucket in $region"
aws s3api head-bucket --bucket "$bucket" 2>/dev/null >&2 ||
  aws s3api create-bucket --bucket "$bucket" --create-bucket-configuration "LocationConstraint=$region" >/dev/null
aws s3api put-public-access-block --bucket "$bucket" --public-access-block-configuration \
  BlockPublicAcls=true,IgnorePublicAcls=true,BlockPublicPolicy=true,RestrictPublicBuckets=true
aws s3api put-bucket-policy --bucket "$bucket" --policy '{"Version": "2012-10-17", "Statement": [{
  "Sid": "OnlyOverTls", "Effect": "Deny", "Principal": "*", "Action": "s3:*",
  "Resource": ["arn:aws:s3:::'"$bucket"'", "arn:aws:s3:::'"$bucket"'/*"],
  "Condition": {"Bool": {"aws:SecureTransport": "false"}}}]}'
# Test builds are half a gigabyte each. What people get is kept under releases/ and stays.
aws s3api put-bucket-lifecycle-configuration --bucket "$bucket" --lifecycle-configuration '{"Rules": [
  {"ID": "old-builds", "Status": "Enabled", "Filter": {"Prefix": "builds/"}, "Expiration": {"Days": 30}},
  {"ID": "broken-uploads", "Status": "Enabled", "Filter": {"Prefix": ""},
   "AbortIncompleteMultipartUpload": {"DaysAfterInitiation": 1}}]}' >/dev/null

echo "== $role, for $us"
aws iam get-open-id-connect-provider --open-id-connect-provider-arn "$provider" >/dev/null 2>&1 ||
  aws iam create-open-id-connect-provider --url "https://$issuer" --client-id-list sts.amazonaws.com >/dev/null
trust='{"Version": "2012-10-17", "Statement": [{
  "Effect": "Allow", "Action": "sts:AssumeRoleWithWebIdentity", "Principal": {"Federated": "'"$provider"'"},
  "Condition": {"StringEquals": {"'"$issuer"':aud": "sts.amazonaws.com"},
                "StringLike": {"'"$issuer"':sub": [
                  "'"$us"':ref:refs/heads/dev", "'"$us"':ref:refs/heads/main", "'"$us"':ref:refs/tags/v*"]}}}]}'
if aws iam get-role --role-name "$role" >/dev/null 2>&1; then
  aws iam update-assume-role-policy --role-name "$role" --policy-document "$trust"
else
  aws iam create-role --role-name "$role" --assume-role-policy-document "$trust" \
    --description "The build workflow of starfall puts its downloads away" >/dev/null
fi
# It may add builds. It cannot read, list or delete anything, nor touch what people get.
aws iam put-role-policy --role-name "$role" --policy-name add-builds --policy-document '{"Version": "2012-10-17",
  "Statement": [{"Effect": "Allow", "Action": ["s3:PutObject", "s3:AbortMultipartUpload"],
                 "Resource": "arn:aws:s3:::'"$bucket"'/builds/*"}]}'

echo "== telling the workflow"
# Not keys, but they name the account, and the logs of a public repository are public.
gh secret set BUILDS_BUCKET --body "$bucket"
gh variable set BUILDS_REGION --body "$region"
gh secret set BUILDS_ROLE --body "arn:aws:iam::$account:role/$role"

echo "== starfall-releases, for the release environment"
# A second role, so test builds can never touch what people get.
repo_api="repos/$repo/environments/release"
gh api -X PUT "$repo_api" --input - >/dev/null <<<'{"deployment_branch_policy":
  {"protected_branches": false, "custom_branch_policies": true}}'
have=$(gh api "$repo_api/deployment-branch-policies" -q '.branch_policies[] | .type + ":" + .name')
grep -qx "branch:main" <<<"$have" || gh api -X POST "$repo_api/deployment-branch-policies" -f name=main -f type=branch >/dev/null
grep -qx "tag:v*" <<<"$have" || gh api -X POST "$repo_api/deployment-branch-policies" -f name='v*' -f type=tag >/dev/null
trust='{"Version": "2012-10-17", "Statement": [{
  "Effect": "Allow", "Action": "sts:AssumeRoleWithWebIdentity", "Principal": {"Federated": "'"$provider"'"},
  "Condition": {"StringEquals": {"'"$issuer"':aud": "sts.amazonaws.com",
                                 "'"$issuer"':sub": "'"$us"':environment:release"}}}]}'
if aws iam get-role --role-name starfall-releases >/dev/null 2>&1; then
  aws iam update-assume-role-policy --role-name starfall-releases --policy-document "$trust"
else
  aws iam create-role --role-name starfall-releases --assume-role-policy-document "$trust" \
    --description "The publish workflow of starfall copies what people get" >/dev/null
fi
aws iam put-role-policy --role-name starfall-releases --policy-name add-releases --policy-document '{"Version": "2012-10-17",
  "Statement": [{"Effect": "Allow", "Action": ["s3:PutObject", "s3:AbortMultipartUpload"],
                 "Resource": "arn:aws:s3:::'"$bucket"'/releases/*"}]}'
gh secret set RELEASES_ROLE --body "arn:aws:iam::$account:role/starfall-releases"
