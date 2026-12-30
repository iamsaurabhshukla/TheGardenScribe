# ENGINEERING_AUDIT

Basis: source review of the uploaded repository.
Console window: main.rs had no windows_subsystem attribute. No GUI: none existed. Nothing typed: not reproduced; the new status lines separate 'no words' from 'typed but not received'.
Symptoms reported for the GitHub build: console window, no UI, popup takes focus, nothing typed.
Likely cause of the last two (not reproduced): releasing Alt after Alt+Space opens the target's menu. 0.3 added a mask key.
