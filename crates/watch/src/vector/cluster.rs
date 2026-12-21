//! Clusters are the people and the places: faces whose codes lie close are one person, shots whose codes lie
//! close are one place.
use super::code::Code;

/// A group number for each code. Each joins the first group whose leader is within `within` bits, or starts one;
/// then every code moves once to the group whose majority code is nearest.
pub fn groups(codes: &[Code], within: u32) -> Vec<usize> {
    let mut leaders: Vec<Code> = vec![];
    let mut label: Vec<usize> = codes
        .iter()
        .map(|c| match leaders.iter().position(|l| l.distance(c) <= within) {
            Some(g) => g,
            None => {
                leaders.push(*c);
                leaders.len() - 1
            }
        })
        .collect();
    let centres: Vec<Code> = (0..leaders.len())
        .map(|g| {
            Code::majority(&codes.iter().zip(&label).filter(|(_, &l)| l == g).map(|(c, _)| *c).collect::<Vec<_>>())
        })
        .collect();
    for (c, l) in codes.iter().zip(label.iter_mut()) {
        *l = (0..centres.len()).min_by_key(|&g| centres[g].distance(c)).unwrap_or(0);
    }
    label
}
