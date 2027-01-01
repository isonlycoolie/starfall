# The visit of someone who speaks: also their very first request.
step "the microphone is asked for"; press Speak; sleep 4; picture
for by in UserNotificationCenter universalAccessAuthWarn; do press Allow "$by"; press OK "$by"; done
sleep 2; picture; alive
step "the first request is spoken"; sleep 6; speak "Please say hello to my friend."; expect "end  " 60; picture
step "a job is spoken"; sleep 2; speak "Open the calculator."; expect "end  " 60; picture
step "talk that is no job"; sleep 3; jobs=$(said | grep -c " job  "); speak "Okay. Yeah."; sleep 7; picture; [ "$(said | grep -c " job  ")" = "$jobs" ] && echo "ok" || fault "it took talk for a job"
step "what the bubble shows while one speaks"; speak "Please tell me slowly and with many words what the weather is like today." & talk=$!; sleep 2.8; picture; wait $talk; expect "end  " 60
step "more is spoken while it works"; speak "Task five, take a very long time."; sleep 4; speak "And make it blue as well."; sleep 8; picture; speak "Stop."; expect "end  Stopped" 20
step "a long sentence"; speak "$(printf 'I would like to know how the weather is going to be in the next days, and also whether we should take a coat with us, and then. %.0s' 1 2 3 4)"; expect "end  " 90; picture
step "nobody speaks for a while"; sleep 25; alive; picture
step "spoken again after that"; speak "Are you still there my friend?"; expect "end  " 60
step "the microphone, on and off"; open "$app"; sleep 1; for _ in 1 2 3 4; do press "Stop listening"; sleep 1; press Speak; sleep 1; done; alive
step "written while it listens"; ask "task 21, in writing"; expect "end  Done..Task 21" 60; picture
step "the sound of the computer ends"; sudo killall coreaudiod; sleep 8; alive; picture
step "ended while it listens"; open "$app"; sleep 1; osascript -e 'tell application "System Events" to keystroke "q" using command down'; sleep 4; quit=1
finish
