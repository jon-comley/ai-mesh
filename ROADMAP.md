# ai-mesh — Roadmap

Living list of **outstanding** work. **The one exception to the ordering below is the
Priority 1 block immediately after this preamble** — that is deliberately first because it
is first. Everything after it is kept in the order it was tracked in the original
`docs/roadmap.md` before the split, not re-sorted by priority — read the whole file rather
than assuming top-to-bottom urgency; entries carry their own dates.

**Finished work lives in [`HISTORY.md`](HISTORY.md)**, which keeps this file to what
still needs doing. Split out of `docs/roadmap.md` on 2026-08-14 — that file mixed roughly
2,100 lines of finished phases with open ones, which is the same content made harder to
find (see `ventures/strategy/documentation.md`, and `ventures/PRIORITIES.md` item 7).
Where a phase had both finished and open sub-parts (Phase 11 and its sub-phases, Phase
11.7, several review backlogs), only the still-open sub-sections are here — see
HISTORY.md for the same heading's finished parts. Several entries carry a long record of
what was investigated and rejected along the way; that reasoning is preserved
deliberately, not padding, so read the whole entry before picking one up.

## ⚠️ PRIORITY 1 — beelink1 fTPM: golden state re-applied and VERIFIED (2026-09-09)

**The fix is in, and for the first time it was checked from the OS rather than believed
off the BIOS screen.**

| Check | Result |
|---|---|
| `(Get-Tpm).TpmPresent` | **`False`** |
| `(Get-Tpm).ManufacturerIdTxt` | **blank** — not `MSFT` |
| TPM-WMI `1025` since boot | **none**; last one 2026-08-30 02:11:29 |
| BugCheck `1001` since boot | **none**; last one 2026-08-30 02:11:20 |
| `EnableUlps` / `PP_SclkDeepSleepDisable` | `0x0` / `0x1` — `just fix-node` applied |

**Do not read "no crashes since 30 August" as stability — the box was switched off for
that entire period.** The only evidence that counts is uptime from 2026-09-09 onwards.

**It survived a reboot, which is the first real test — 2026-09-09 01:29.** The BIOS
setting held across a power cycle: `TpmPresent` still `False`, and strictly since boot
**0 × Event 1025, 0 × BugCheck 1001** out of 268 System events. Clock correct, and it came
back on **the reserved address** rather than a new one, so the DHCP reservation is working
— made against the **Wi-Fi** MAC, since the wired NIC is unplugged.

**One trap for anyone reading this event log.** A single Event 41 appears inside a
"since boot" filter and is *not* a new crash: it is the earlier hard power-off, stamped
**02:26:58 on the pre-fix clock**, which sorts as later than a boot stamped 01:29 on the
corrected one. **The clock correction makes time-filtered event queries unreliable across
that boundary** — read the timestamp against which clock was running, not against the
boot time.

**Windows Update is now locked down**, which is the mechanism this file added on 09-08:
`NoAutoUpdate=1`, `AUOptions=2`, **`ExcludeWUDriversInQualityUpdate=1`** (the one that
protects both GPU offload and the TPM level, since Adrenalin and PSP firmware arrive as
driver updates), and the feature release pinned — `TargetReleaseVersion=1`,
`TargetReleaseVersionInfo=25H2` on build 26200.

### What tonight cost us, and what it taught

**The clock test was never valid on this box, and that is worth knowing before it is
suggested again.** `w32time` was **Stopped** and set to **Manual** — it has never been
keeping time. So a drifting RTC was expected with or without a healthy CMOS cell, and the
"does the clock hold" discriminator proposed on 09-08 could not have answered anything.
Now fixed: service **Automatic**, `time.windows.com` + `uk.pool.ntp.org`, and the clock
went from **70 minutes fast** to correct.

**A CMOS reset was needed to get a picture at all**, which resets the RTC and therefore
destroyed the other half of that evidence anyway. The board came up with no display on
either HDMI and nothing on the network; the reset on the back recovered it, and Windows
then needed its own recovery ("continue and boot to Windows") after the run of dirty
shutdowns.

**BIOS version, recorded as a baseline rather than a finding:**
`HPT.8xxx.SER8.V035.P8C0M0C15.14.Link`. **This is not evidence of a firmware change** —
the `AMI v2.22.1293` in `docs/windows-node-setup.md` is the AMI setup-utility version,
which is a different label from the OEM firmware string. Nobody recorded this string
before, so it is the baseline from now on and a future change to `V035` *is* checkable.

**The battery is still untested and still deferred**, per Jon: *"lets do the other things
first before i start taking the beelink apart and see how it goes."* Nothing tonight
either confirmed or cleared it.

### It is on Wi-Fi now, deliberately, and that changes the risk

**Jon, 2026-09-09: it has moved upstairs, away from the router — the wired 2.5GbE is
gone.** So the MAC recorded in `infrastructure/network.md` is the *wired* NIC and no
longer the one that matters, and **a DHCP reservation has to be made against the Wi-Fi
MAC or it will do nothing.**

**The consequence worth carrying:** the 2026-08-12 note that "everything wired stayed up"
during a Wi-Fi outage no longer protects this node. Wi-Fi is now its only link, which
makes the AX200 power-management fix in `fix-node` load-bearing rather than
belt-and-braces, and means a dropped link is indistinguishable from a crashed box until
someone walks upstairs.

**Papercut, not yet fixed:** `nodes/beelink1.env` holds `NODE_HOST=beelink1.local`, and
`.local` does not resolve from WSL — so every remote command needs the IP passed by hand.
The address is deliberately **not** committed here because this repo is public. The proper
fix is to let `NODE_HOST` be overridden from the environment.

---

## Superseded — the 2026-08-30 storm entry, kept for the record

**Blocked on physical access to the box. Nothing else on beelink1 is worth doing until
this is closed — the node cannot hold an uptime long enough to serve inference.**

**The box is powered off right now** (clean `shutdown /s /t 0` at 02:15:20, confirmed
off the network by 02:15:35). **Wake-on-LAN is disabled** (`WakeOnMagicPacket = Disabled`,
verified live, not read off a doc — it was turned off deliberately on 2026-06-11), so it
comes back **only** on the physical power button.

**Evidence pulled live before it was shut down:**

| Check | Result |
|---|---|
| `(Get-Tpm).TpmPresent` | `True` — `TpmReady` and `TpmEnabled` also `True` |
| `(Get-Tpm).ManufacturerIdTxt` | **`MSFT`** — Pluton is running |
| TPM-WMI `1025` | 18 s after boot (01:49:07), plus 01:40:48 and 01:33:38 |
| BugCheck `1001` | `0x00000133`, param2 `0x1e00` — 01:40:39 |
| Kernel-Power `41` / EventLog `6008` | 01:33, 01:40, 01:48 |
| GPU driver | `32.0.31007.5012` (2026-05-12) — unchanged, innocent |
| `ai-mesh-agent` | Running / Automatic — restarting into a crashing OS |

**Cadence ~7 minutes** — three boots in the fifteen minutes to 01:48. That is the fastest
storm on record: 07-01 ran at ~22 min, 08-12 at ~11 min.

**`ManufacturerIdTxt = MSFT` is the diagnosis.** It means the Trusted Platform Module is
enabled at the level, which is precisely the trap corrected on 2026-06-25 and walked into
again: **disabling Pluton alone has never stopped it.** It is also the third time the node
has been *believed* fixed while the TPM was actually running.

**Do not quote a regression number for this — the existing ones do not agree.** The
2026-07-01 entry in `docs/windows-node-setup.md` is headed "5th" while its own body counts
"4th"; both it and the 2026-08-12 banner omit 06-24/25 entirely and count 05-28, which was
the original *fix*, not a regression. Use the list, not a count. Storms carrying the
`0x133`/`param2=0x1e00` signature since that fix:

`06-02` · `06-04` · `06-24/25` · `07-01/02` · `08-12` · `08-20/21` · `08-30`

**The 08-20/21 burst was found in the event log tonight and had never been written down** —
15 bugchecks between 15:36 on the 20th and 01:11 on the 21st, ~22 min apart. Whether it and
08-12 are one unbroken run or two is unknowable from here: no fix was applied between them.

**The fix, at the box:**

1. BIOS → Advanced → SOC Misc Control → Trusted Platform Modules → set the **Trusted
   Platform Module level itself to `Disabled`**. Not Pluton. Not "Security Device Support"
   under Trusted Computing — that only hides the TPM from Windows while the PSP keeps
   running.
2. **Replace the CMOS battery.** On the sixth regression, "the board is not holding BIOS
   settings across power events" is the standing explanation and the only durable fix;
   everything else is re-applying a setting that will fall out again.
3. Verify, do not assert: `(Get-Tpm).TpmPresent` must return **`False`**, and **no Event
   1025** may appear after the next boot. Anything else means it is still storming.

**If it comes back again, stop re-applying the BIOS setting** and execute the
standing plan already recorded on 2026-06-02: rebuild beelink1 on Windows IoT Enterprise
LTSC, or move it to Linux and leave the Windows/AMD-PSP class of fault behind entirely.

### It came back — 2026-09-08, and the plan is narrowed rather than executed

**Jon: beelink1 stays on Windows.** *"i do want to run this on windows because i want
to prove ai-mesh is cross platform."* That is a product reason, not a preference, and it
settles half the standing plan: **moving it to Linux is off the table.** Windows IoT
Enterprise LTSC is not — it is still Windows, still the same agent and NSSM service, and
still proves the same point, while removing feature updates permanently rather than by
policy. Kept in the pocket, not being done yet.

**Order of work agreed with Jon: everything that does not need the case open, first.**
The BIOS golden state, blocking updates, and verification. **The CMOS battery is
deferred until that has been given a chance** — *"lets do the other things first before
i start taking the beelink apart and see how it goes."*

**Worth stating plainly: the battery has never actually been replaced.** It has been the
leading durable fix since 2026-07-01 and appears in this file, `infrastructure/roadmap.md`
and `docs/windows-node-setup.md` as the thing to do. No entry anywhere records it being
done. Three months of re-applying a setting instead.

**A second mechanism, and it has never been written down.** Every reversion has been
explained as the board losing its settings, which is why the battery is the standing fix.
But **AMD PSP and Pluton firmware can be delivered through Windows Update as a firmware
update**, and that can re-enable the TPM level. That would explain the thing the battery
theory exists to explain — settings reverting with no CMOS reset — while the battery is
perfectly healthy. It also makes Jon's own instinct right: *"I think we must of had a
system update that screwed it."*

**The discriminator, and this is the part that keeps getting destroyed.** Three cheap
checks separate the two explanations, and **all three have to be taken before the golden
state is re-applied**, because re-applying it is what has erased the evidence at every
previous recurrence:

1. **Does the clock hold?** Note the BIOS clock, pull the power at the wall for five
   minutes, boot back into the BIOS. Lost time means the battery. **Time held means the
   battery is probably innocent** and four recurrences were blamed on the wrong thing.
2. **Is the BIOS still AMI `v2.22.1293`?** Anything else means firmware moved, which is
   the mechanism above and the smoking gun.
3. **Cell voltage, if a multimeter is to hand.** Under ~2.8 V settles it outright, and
   unlike the clock test it works even if the clock has been holding.

**Photograph the Trusted Platform Modules page before changing it.** Nobody has ever
captured what it actually read at the moment of a storm — only what it read after being
fixed.

**And block updates regardless of which explanation wins**, because it is free and it
covers mechanism two: Group Policy → Windows Update → *Configure Automatic Updates =
Disabled*, ***Do not include drivers with Windows Updates = Enabled*** (Adrenalin and
firmware both arrive that way), and *Select the target Feature Update version* pinned to
the current build. Disabling `wuauserv` is not durable — Windows re-enables it.

**Address moved.** beelink1 has a new LAN address and `pi1` was not on the subnet at
all — the coordinator is unreachable independently of this. **The addresses and MACs live
in `infrastructure/network.md`, which is a private repo, and are deliberately not quoted
here: this one is public.** Both moves are downstream of the missing DHCP reservations
recorded there, which is the thing that keeps turning "the node is down" into a routing
hunt.

Full incident history: [`docs/windows-node-setup.md`](docs/windows-node-setup.md).

## Context usage on each terminal (Jon 6 Nov: "need to keep an eye on context usage, add this at some point")

Show how full each agent terminal's context is, beside its spend, so a long session gets cleared before it costs. Goes with "Clear on next open" (built 6 Nov).

## A central organiser for housekeeping and long-running tasks, one day (Jon, 1 Dec 2026: "we shouldn't really have to watch this")

- One housekeeping job in lenovo1's nightly; keep-rules for every machine in one file (builds, archives, run outputs, Docker images, logs).
- Each night: memory, swap, disk and out-of-memory kills on every node; one line a night, an email only when a limit is crossed.
- Long-running tasks (ox's jobs, wl tasks, phone runs) record when they started and when they should end; the nightly flags anything stuck or overdue.
- Found by hand on 1 Dec: lenovo1 kept 124 APKs (17 GB), three unused 7.8 GB routing images, an uncapped journal (now 500 MB); mac1 kept 130 Xcode archives (56 GB), 114 ipas. About 90 GB cleared. Still piling up, not cleared: mac1 `ipad-shots` (12 GB), `large-text` (5.9 GB), simulators (16 GB), `.npm` on both, lenovo1 `.gradle` (15 GB).

## The laptop's ox watchers under systemd (Jon, 3 Dec 2026: "it should and sounds pretty simple so why no worky?")

- Two scripts on the laptop (`~/.cache/ox/ox-watch.sh`, marks; `ox-limit-watch.sh`, the usage limit and a stalled step) tell the laptop's Claude when ox needs it.
- They wake it by exiting, so each wake needs a restart by hand, and a killed watcher looks the same as a quiet one. The marks watcher died twice on 2 Dec with no line written.
- To do: run both as systemd user services that restart themselves and write each wake to a file the session reads.

## ox's account switched with one command (Jon, 3 Dec 2026: "roadmap this")

- Today a switch between the Pro and the Ultra account is a browser sign-in on mac1, and ssh cannot do it plainly: the sign-in lives in the login keychain, which an ssh session cannot read or write.
- To do: `claude setup-token` makes a long-lived token for an account, and Claude Code uses it when it is set as `CLAUDE_CODE_OAUTH_TOKEN`. One token per account kept on mac1, with ox's tick script reading whichever is selected, makes a switch one command with no browser.
- Check first, on mac1: that the token wins over a sign-in already in the keychain. Costs one browser sign-in per account to set up, and two secrets in files on mac1 (mode 600).

## A review of the whole AI agent setup (Jon, 3 Dec 2026)

- One read of everything that runs an agent: ox on mac1 (tick, job.py, the board, pause and kick), the laptop session and its watchers, Desk and Standards on lenovo1, the wl agent and its queue, the review pipeline, the handover file and memory.
- For each: what starts it, what restarts it, how it tells anyone it has stopped, what it costs, which account and model it runs on.
- Out of it: a list of what to fix, what to merge and what to drop. Goes with the central organiser above.

## A clean dashboard name, one day (Jon 4 Nov)

`mesh.glebefish.com` instead of `https://lenovo1.tail3c4ee3.ts.net/`. Tailnet only, so it
needs a certificate for the custom name (Cloudflare DNS challenge) in front of the dashboard.

## AI gate and grounds keeper (idea, Jon 4 Nov: "a fun one... maybe not")

A fun little project, not committed to: a general gate and grounds keeper. What it looks after is decided as we go.

## Agent terminals and a work-laptop worker (agreed 2026-11-04, not started)

Every tile opens its agent full screen as a real `claude` terminal, opening on a Haiku summary;
the session carries on after Jon leaves and the tile shows done or needs you. Haiku first,
escalating only when needed, with a cost line per tile and limit notifications. Work-laptop tasks
are talked through on lenovo1 and queued, then run on the laptop when it is on, never pushing
or installing without Jon's yes. Built 4 Nov except the first real task on the laptop. Plan:
[`plans/agent-terminals.md`](plans/agent-terminals.md).

## IT worker on lenovo1, for Cyber Essentials (agreed 2026-11-03, not started)

A local worker like the mac1 orchestrator, with its own tile on the Workers page. First job, the monthly
patch check due 2026-12-01: SSH over Tailscale to GF-001 (Jack's laptop) and Jon's machines, run the check
half of `standards/tools/laptop-setup.ps1`, file the report in Drive `Records/IT-PRO-003/`, raise failures
in the standards hub. Waits on: IT-PRO-001 keeping SSH on (Tailscale only) instead of removing it, and
IT-PRO-003 patch management, both drafted by the Standards agent for Jon's approval (standards hub idea 3).

## The bench brought up to standard (Jon, 30 Nov 2026: "get this bench in shape for the modern world")

The first monthly patch check (IT-PRO-003 section 4, run by hand on 30 Nov, read only) found the lab
machines well short of the standard. Reports: Glebefish's Drive `Records/IT-PRO-003/`, one a device.
mac1, lenovo1 and beelink1 are in scope (Jon, 27 Nov: they hold company code or credentials). Dates are
the procedure's: 14 days for a security update, 30 days for the rest.

**What was found**

- **beelink1** (Windows 11 Pro 25H2): no security update installed since 12 August; no BitLocker; the
  screen never locks; the one account is an administrator.
- **mac1** (macOS 26.6.2, installed 9 Sept): macOS 26.7.3 and Safari 27.2 waiting; FileVault off;
  firewall off; screen lock off.
- **lenovo1** (Ubuntu 26.04.1): security updates automatic and current, a restart owed; ufw inactive;
  disk not encrypted.
- **OmniLink1** (Jon's laptop): updates, firewall and Defender pass; the daily account `jonno` is an
  administrator, with a second admin account `admin`; device encryption and lock on wake not proven.
- **Not checked:** pi1 and the other Raspberry Pis, GF-001, the phones, the router.

**The work, in order**

1. **Updates, by 14 Dec.** beelink1: started 30 Nov (a one-off SYSTEM task, software updates only),
   then a restart and a check that KB5132061 is in. mac1: 26.7.3 and Safari after the Vanround release,
   never during a run (it restarts). lenovo1: one restart when the agents and phone runs are idle.
2. **Updates that keep themselves up.** beelink1 went three months without one: find out why (active
   hours, a paused update, the box never restarting) and set it to install and restart by itself at
   night. mac1: automatic security responses on, the system update on a day Jon picks. lenovo1 already
   does it; add the nightly restart when one is required and nothing is running.
3. **Firewalls, by 30 Dec.** lenovo1: ufw on, allowing only what the mesh uses (ssh, the coordinator and
   dashboard, MQTT, the agent pages), each port listed from what is listening first. mac1: the
   application firewall on, with ssh, screen sharing and the build tools allowed. Proved by one gated
   phone run and one ai-mesh deploy after each.
4. **Disk encryption, by 30 Dec, or a written reason.** OmniLink1 first (it leaves the house): prove
   device encryption is on, recovery key in Bitwarden. beelink1: BitLocker with the TPM, so it still
   starts unattended. mac1: FileVault stops an unattended restart at the unlock screen; either accept
   an unlock by hand after each restart, or record why not. lenovo1: LUKS on a running server means a
   reinstall; decide between that and a recorded reason (it never leaves the house).
5. **Accounts and screen lock, by 30 Dec.** OmniLink1: `jonno` made a Standard user, `admin` the one
   admin (check WSL, Docker and the device tools still work first). beelink1 and mac1: one admin
   account kept for upkeep, the daily and automation account Standard where the test runs allow it,
   screen lock on where a run does not need the screen; where it does (mac1's phone and Safari legs,
   `mac1-unlock.sh`), the reason written down.
6. **The rest of the check.** pi1 and the other Pis (27 Nov: hold no company accounts, settled at the
   Cyber Essentials application), the router's firmware date, GF-001 and the phones.
7. **Then the IT worker below does it monthly**, so the next check is not by hand.

Every "or a written reason" is Jon's choice and goes to the Standards agent, since it sets the Cyber
Essentials scope. Nothing here is decided beyond item 1.

## pi1 is a single point of failure: the whole mesh went down, 2026-10-13

**Moved 2026-11-04: the coordinator runs on lenovo1** (`192.168.1.47`, ports 9000 and 9001, its
state in `lenovo1:/var/lib/ai-mesh`, the sensor push timer with it). Every node points there.
pi1's coordinator is stopped and disabled with its state left in place, so going back is
`systemctl enable --now` on pi1 and the old `COORDINATOR_IP`. **Still on pi1:** MQTT and
Zigbee2MQTT, until the Zigbee antenna is on ethernet; then they move to lenovo1 too.
The rest of this section is the October story.

pi1 dropped off the network around 03:30 and Jon had to power-cycle it by hand.
With no other host able to coordinate, everything stopped: the agents, the
dashboard, the lights' automation and the gated test runs that need pi1's Pixel.

**Found on the way back: lenovo1's agent was never given the coordinator's
address.** `nodes/lenovo1.env` pins `COORDINATOR_IP`, but the installed unit did
not have it, so the agent fell back to mDNS, which does not cross the Velop and
Orbi meshes, and then to 127.0.0.1. It had been connected before the reboot and
could not find pi1 after it, so the dashboard showed lenovo1 down while the box
was up. Fixed on the box with a drop-in,
`/etc/systemd/system/ai-mesh-agent.service.d/coordinator.conf`; **the deploy
path that wrote the unit without the env file's values still needs fixing**, or
the next `deploy-node lenovo1` takes it away. Check the other nodes' installed
units against their `nodes/*.env` too (mac1 not yet checked).

**What to build, in order** (Claude's proposal, not yet agreed):

1. **pi1 recovers on its own.** The hardware watchdog (`RuntimeWatchdogSec=15`
   in `/etc/systemd/system.conf`) for a hang; a timer that pings the router and
   restarts the Wi-Fi, then reboots, after about five minutes without an
   answer, for "up but off the network". **And a cable**: pi1 is still on weak
   Wi-Fi, the likeliest cause of this and of most earlier drops.
2. **Nightly copy of the coordinator's state** (`ai_mesh.db`, and the cert, key
   and state in `~/.config/ai-mesh/`) to lenovo1. `plans/coordinator-on-pi1.md`
   called for this backup; it was never built.
3. **Nodes find the coordinator by a name, not pi1's address.** Every
   `nodes/*.env` pins the address, so moving the coordinator means editing six
   machines. A Tailscale or LAN name moves in one place.
4. **`just failover-coordinator lenovo1`**, and back again: stop pi1's
   coordinator if reachable, start lenovo1's from last night's copy, move the
   name. **Run by hand, not automatic**: two coordinators each writing their
   own SQLite history is worse than a few minutes down.
5. Later, if wanted: the MQTT broker and Zigbee2MQTT able to move too (the
   SLZB-06 is on the network, not on pi1), so the lights survive a failover.

## Code reviews on mac1: live since 2026-10-10, two checks still open

mac1 runs scheduled code reviews of the GitHub repos with local models,
handing review and check tasks to every free machine, while pi1 keeps home
commands first (pausing review work when a light command needs its machine).
Full write-up: [`docs/code-review.md`](docs/code-review.md).

Deployed 2026-10-10 from branch `claude/adoring-cerf-h3nz8p` (not yet on
main); what went live and what it taught is in HISTORY.md.

**Still to do:**

1. **Known-bugs check.** Both bugs in the doc were fixed before the first run
   (`1f0ae7d` for the cheapest-option invoice), so a clean report proves
   nothing. Review a branch that puts one back (`just review-now dashboard
   branch:<name>`).
2. **A light command during a run** answers in the usual time.
3. **Merge the branch to main.** Until then, `just update-coordinator` or
   `just update-node mac1` from main would take the review feature off.
4. **Bench numbers** in `docs/model-selection.md`: memory, and reading speed
   at more lengths than the four in the doc.
5. **Two slots:** b9444 already starts mac1 with `n_parallel = 4` and a
   unified cache by itself, and `--parallel 2 --kv-unified` starts cleanly on
   a spare port. Uncommenting `LLAMA_PARALLEL=2` would *lower* it from 4 to 2,
   so decide what is wanted before touching `nodes/mac1.env`.
6. **Reading-time model** (`codereview::assign`) assumes a fixed tokens/s, but
   speed falls about 15x from 4k to 100k. Harmless at the 32k cap; wrong if
   the cap is raised.
7. **Downloads keep the preallocated size:** `set_len` uses the recipe's size
   estimate and is never trimmed back, so mac1's coder GGUF has ~1.07 GB of
   zeros on the end (it loads fine).
8. **`just deploy-node beelink1`'s auto-load** was acknowledged and never
   reached the agent, which had just restarted for credentials; a second
   `just load-model` worked.
9. Later: a second model slot per agent, so mac1 can keep `qwen2.5:14b` for
   home control beside the coder; test and lint output as review context for
   the JavaScript repos.

## Fixed in tree, not yet deployed — the ✕ on a switch card did nothing (2026-08-30)

**Reported by Jon:** clicking the ✕ to take a switch out of a room did nothing, and the
cursor stayed a grab over the button instead of a pointer. Reproduced on a fresh page
load with no drag involved, which ruled out a stuck drag and left only one explanation
for the cursor: the button was not being hit-tested at all.

**Two defects, one behind the other.**

**1. `style.css` disabled every button in the room list, not just the light controls.**

```css
.room-list.zigbee-offline button,
.room-list.zigbee-offline input[type="range"] { opacity: 0.35; pointer-events: none; }
```

`pointer-events: none` takes the button out of hit-testing, so the pointer resolved to
the draggable card behind it — `[draggable="true"] { cursor: grab }` — giving a grab hand
over a ✕ that could not be clicked. It caught room admin that has nothing to do with
Zigbee: remove-from-room, collapse, rename, pin, group add/delete, delete room. Note the
sibling rule for offline *devices* (`style.css:218`) already got this right, exempting
`.room-remove-btn` — the two just disagreed, and the sensor/switch card's ✕ is a
`.device-row-btn`, which nothing exempted. Now scoped with a `:not(...)` list of the
admin buttons; **keep that list in step when a new admin button is added to a room card.**

**2. `zigbeeOnline` was being guessed wrong, so the rule fired when it should not have.**

`inferZigbeeStatus()` held: *"if every known light is offline, the bridge is almost
certainly down."* Every Hue light in the house was offline — because it was 3am and they
were **switched off at the wall**. The bridge was fine: zigbee2mqtt was running and all
27 devices answered. A bulb switched off at the wall is unreachable to z2m in exactly the
same way as one behind a dead bridge, so that inference cannot be made from device state
and has been dropped.

Worse, the heuristic ran on **every render** (`rooms.js:253`, `305`, `466`) and therefore
**overwrote the coordinator's real `ZigbeeStatus` report** each time. The report is now
authoritative and the fallback only covers the window before one arrives — matching what
`health.js` already did with the same event. The wire type is `Option<bool>` and
serialises to `null`, so the tri-state is now handled rather than collapsed to falsy.

The decision moved to its own leaf module, `static/zigbee-status.js`, following the
`drag.js` / `colormath.js` / `solar.js` pattern — `rooms.js` cannot be imported under
vitest, since it reaches `layout3d.js`'s dynamic `import('three')`. Seven tests in
`frontend/zigbee-status.test.js` pin the tri-state and the regression; the frontend suite
is 28 green and `cargo check -p coordinator` is clean.

**⚠ Not live.** The dashboard assets are compiled into the binary with `include_str!`, so
pi1 keeps serving the old JS and CSS until the coordinator is rebuilt and redeployed
(`just deploy-coordinator pi1`). Nothing changes on Jon's screen before that. Confirmation
that the ✕ actually works is still outstanding, and the banner disappearing is the
first thing to look for.

**Worth keeping:** the false positive only became visible at night. Any heuristic that
reads "everything is off" as "everything is broken" will look correct all day and be
wrong every evening.

## Hunts / eBay Bargain Finder: live on real eBay data since 2026-09-09; goal-aware ranking live since 2026-09-14; category and price filters and the describe-it-in-words chat live since 2026-09-25

`plans/ebay-bargain-finder.md` is fully implemented and deployed to pi1:
the `ebay` crate, registry persistence, coordinator HTTP API, background
per-hunt timer with startup re-arm, and the Hunts dashboard tab. Full
workspace test suite and clippy are clean; live-verified against the running
coordinator (config round-trip, hunt CRUD, `run-now`, `analyze` validation,
static assets/tab) and the eBay OAuth call path was genuinely exercised
(clean auth failure with placeholder credentials, handled gracefully).

A production Browse API keyset was issued 2026-07-15. Generating it required
satisfying eBay's mandatory **Marketplace Account Deletion/Closure
Notification** endpoint field — undocumented in `docs/ebay-hunts.md`'s
walkthrough, and a real blocker since it demands a publicly-reachable HTTPS
URL that pi1 (LAN/Tailscale-only) can't serve directly. Hunts never uses
OAuth user tokens (Browse API only needs an app-level client-credentials
token), so no eBay user PII is ever stored and the notification itself needs
no real handling — just the verification challenge response. Solved with a
standalone Cloudflare Worker (`your-worker.example.workers.dev`,
deployed via `wrangler` CLI rather than the dashboard's web editor, which
repeatedly corrupted pasted code) that computes the SHA-256 challenge
response and 200s any deletion POST. Decoupled from home infra on purpose —
it has to answer eBay's periodic re-verification checks regardless of
whether pi1/Tailscale is up.

**Exercised with real eBay data (updated 2026-09-14).** Three hunts have run
unattended on their timeslots on pi1 since 2026-09-09, producing 210 finds and
ntfy pushes — the credentials, search, scheduled timer and push steps that
used to be listed here as "next" are all done.

**Verdicts were silently failing until 2026-09-14** — every call 404'd on a
retired OpenRouter `:free` slug and was logged as a bare "HTTP 404". Fixed by
switching pi1 to Groq `openai/gpt-oss-120b` and logging the provider's message;
see HISTORY.md.

**Hunts no longer depend on one provider (live on pi1 2026-10-05).** Every Hunts
AI call (search terms, ranking, verdicts, the describe-it chat) goes through the
`llm-rotation` crate: Groq first, as chosen on the Online AI tab, then every
other provider with a saved key, free before paid (OpenRouter, Mistral, then
Claude Haiku 4.5 and GPT-4o mini). One that runs out is rested: 15 minutes for a
rate limit or timeout, 6 hours for no credit or a rejected key. Mistral was
added as a preset and its key saved on pi1 the same day. **Open:** pi1 has no
Gemini key (the glebefish site's is a Cloudflare secret), and whether the
Anthropic and OpenAI accounts hold any credit is unknown; without it they are
simply rested. Chat (`intent.rs`) uses the same order and rests since
2026-10-06, keeping its own loop so every provider's failure still reaches the
dashboard.

**Bargains-first was reverted the same day — it hid every recent find.** 74 of
212 finds came back `bargain:`, against a 50-row response cap, so the list was
50 bargains and nothing newer than four days old. Ordering is now newest-first
with exact keyword matches on top; the cap is 300 and `SEARCH_LIMIT` is 100.
See HISTORY.md.

**Hunts now know what they are FOR (2026-09-14).** `ebay_hunts.goal` is free
text fed to both prompts, and `POST /api/ebay/hunts/{id}/rank` refreshes from
eBay then scores every undismissed find 0-100 against that goal in one call,
with a Best fit order in the ticker. Deployed 2026-09-14 (the running binary had the
route when checked on 2026-09-25); **not yet exercised against the real Groq endpoint.**

**Open:**
- **Hunts made before 2026-09-25 have no category.** They behave as they always did. Open one
  and it can be given a category only by re-analysing a listing (there is no category picker),
  or recreate it from the chat. Only one hunt exists (Mac Mini M4), so this is not urgent.
- **The category can be wrong or absent, and the chat does not say so loudly.** It is the deepest
  category most terms agree on; a mixed shopping list gets none. The chip is there to check and
  remove. If it proves too tight in use, a manual category picker is the fix.
- **Set a `goal` on the three live hunts.** The feature does nothing until
  they have one; the M920q hunts' goal is a headless Playwright CI runner,
  core count first. Until then ranking still scores against the hunt name.
- **The M920q hunts may be pointed at the wrong model.** The `01AJ940` riser
  hunt running alongside them is for M920x/M720q/P330 — the M920q is not on
  that list. Decide whether the riser matters before buying.
- **First real `rank` call is unproven.** ~200 listings in one prompt against
  Groq `openai/gpt-oss-120b`; the parse tolerates prose and fences, but the
  batch size has only been exercised in tests.
- **Ask questions about hunts in the Chat tab — Jon, 2026-09-14, not started.**
  "I would like to be able to ask questions about the hunts in the chat tab."
  Wants natural-language queries over stored finds ("what's the cheapest
  six-core I've seen", "has anything better than X turned up") rather than
  reading the ticker. Shape is not decided: the two candidates are (a) a tool
  the chat path can call, which needs whatever tool-calling the coordinator's
  chat already has, and (b) stuffing a compact digest of the current finds
  into the chat system prompt, which is cruder but needs no tool wiring.
  `unreviewed_finds` already returns the uncapped set a digest would be built
  from. Note finds carry titles only — no descriptions, no photos — so the
  answers are bounded by what an eBay title says.
- **Judge now (2026-10-05)** gives every unjudged live find a verdict, 40 per
  call through the rotation, once per scheduled check: used, it is refused
  until the hunt's timer has run again. On pi1 that day 190 of 191 finds had
  no verdict.
- **Why so many were unjudged, fixed 2026-10-05:** a cycle sent every listing
  eBay returned, seen or not, in one verdict prompt. For the car hunt that is a
  few hundred, and the reply came back empty ("empty or unparseable
  response"), so the new ones went unjudged. A cycle now judges only listings
  it has not seen, 40 per call.
- Watch the next few cycles' journal for `LLM provider failed` and
  `ebay bargain-verdict LLM call failed` to confirm the rotation moves on when
  Groq runs out, on a real batch, not just the test prompt.

**Timeslot picker reworked (2026-07-15):** the original UI was a fixed
00–23 hourly grid, and a CSS specificity bug (`.ebay-editor button` was
unintentionally more specific than `.ebay-slot`/`.ebay-slot-on`) meant the
"selected" highlight never actually rendered — clicking silently did
nothing. Replaced with a `type="time"` picker + removable chip list (same
pattern as the search-terms box), live-verified working on pi1. The
backend already stored timeslots as arbitrary minutes-since-midnight
(`ebay/src/schedule.rs`), so this was purely a frontend fix/upgrade — no
API or schema change.

**⚠ No cap on timeslots-per-hunt or total daily eBay calls.** Each hunt
firing makes one Browse API call per *enabled* search term
(`run_hunt_cycle`, `coordinator/src/http/api/ebay.rs`), so daily call
volume ≈ hunts × active terms/hunt × timeslots/day — and now that
timeslots are freely user-added rather than capped at 24 (one per hour),
that product has no ceiling. eBay's Browse API typically grants ~5,000
calls/day (exact figure depends on what the specific application was
approved for; see `plans/ebay-bargain-finder.md`'s original risk note),
and realistic hand-entered usage sits nowhere near that, but there is
**no enforced guard today** beyond a log line + skip-this-cycle if eBay
actually returns a 429 (`EbayError::RateLimited` handling, same file).
Worth a soft cap or running-total warning if hunt/timeslot count grows.

## Music / Spotify — code-complete, NOT yet live-tested (2026-07-12)

All build phases of `plans/spotify-music.md` are implemented and committed
(wire types + capability skeleton → coordinator `music_control` routing →
Spotify Web API control plane + OAuth tooling → librespot playback engine →
`just test-music` smoke recipe → snapcast multi-room transport). Unit tests,
clippy, and the aarch64 cross-builds (agent + librespot 0.6.0) are green.

**⚠ Nothing has run live yet — deployment is blocked on Phase 0: awaiting
Spotify Premium membership** (playback control is Premium-only; the developer
app + both OAuth logins come after signup — walkthrough in `docs/music.md`).

Rollout once membership exists:
1. `just deploy-coordinator pi1` + `just deploy-node pi2` — together (WIRE_VERSION 10→11; pi2 also gets snapserver installed)
2. `just test-music` — routing asserts pass, playback warns
3. `just spotify-auth` → `just spotify-push-creds pi2`
4. `just deploy-librespot pi2` → `just spotify-login pi2`
5. `just test-music` — fully green, audio from the pi2 Bluetooth amp

Deploy-time verification items (assumed from docs, never exercised):
librespot's blocking open of the snapserver FIFO, snapserver `mode=create`
perms under the agent user, snapclient honoring `PULSE_SINK`. Fallback for
A/B debugging: commit `f057990` still has the pre-snapcast direct-pacat
pipeline. Deferred by design: the `music_control` `rooms` param until a
second room speaker exists (`plans/spotify-music.md` Phase 6).

## Phase 9 — Remaining Cluster Nodes (In Progress)

- **Mac Studio M4 Max (`mac1`)** — **the hardware is here and running as of 2026-09-09**, with an iPhone attached to it. Not on the mesh yet, and the line below used to say the wrong thing about how to get it there.

  ~~cross-compile for `aarch64-apple-darwin`~~ — **that is not possible from this machine and the plan should stop saying it is.** Checked 2026-09-09: `rustup target list` offers `aarch64-apple-darwin` but it is **not installed**, there is **no osxcross** at `/opt/osxcross`, and **no `o64-clang`/`oa64-clang`** on `PATH`. Cross-compiling Rust to macOS from Linux needs osxcross *plus* an Apple SDK, which is a licensing and setup rabbit hole for one binary.

  **Build the agent on the Mac instead.** It costs a `rustup` install there and nothing else, and that machine needs Xcode tooling regardless because it is also becoming the iOS device-lab host for `guv`/`vanround`. This makes `deploy-node mac1` a build-on-target flow rather than a build-here-and-upload one — the first node that works that way, so the recipe needs a genuine third branch rather than a copy of the Linux one.

  **And there is no macOS support in this repo at all yet.** `deploy-node` has `linux` and `windows` branches and falls through to `Unknown NODE_OS` for anything else (`justfile`, the `esac` around line 428); `scripts/` holds `install-node-linux.sh` and `install-node-windows.ps1` and nothing for macOS. `docs/cross-platform.md` describes the intended macOS shape (launchd, macOS llama-server tarball, zsh/bash provisioning) but none of it is written.

  **What it needs, in order:** `scripts/install-node-macos.sh` (launchd rather than systemd, llama-server from the macOS release tarball), a `macos` branch in `deploy-node` that builds on the target, `nodes/mac1.env`, and the docs updated to match. The wire protocol and scheduler already treat every OS identically, so none of that is protocol work.

  ✅ **Established 2026-09-09 — and the claim this line used to make was wrong.** It said this WSL shell has "no LAN path at all". It has one: `pi1` answers SSH from here on **`192.168.1.103`** and returns its hostname. The check behind that claim tested `pi1.local` — mDNS, which WSL cannot resolve — and read a name-resolution failure as a connectivity failure. **Use IP addresses from this box, not `.local` names.**

  **`mac1` is `jonno@192.168.1.121`** — macOS 26.5 (25F71), `Mac16,9`, arm64, 64GB, 1.8TB free. **It was `.22` earlier the same day**; the lease moved when the SSID changed, so treat the address as volatile. Remote Login is on and sshd listens on tcp4 and tcp6. It is on Wi-Fi (`en1`); `en0` has no address, so the 10Gb Ethernet is unplugged and the address is a DHCP lease against a **randomised** Wi-Fi MAC (`2a:86:fb:fe:e9:80`) — it can move.

  ✅ **Directly reachable from this box since 2026-09-09 — `ssh mac1`, no jump host.** For a few hours it was not, and the cause is worth carrying: **the Mac had joined `ORBI40` on its 6 GHz radio while this box is on the same SSID's 5 GHz, and the Orbi does not bridge the two.** Neither machine could see the other in either direction; both reached `pi1` fine; ARP resolved correctly throughout. **This was the second occurrence of that exact fault in three weeks** — `infrastructure/network.md` had the first one written up, including the instruction to suspect a band split before touching any device's config, and it was still not the first thing checked here.

  Fixed by moving the Mac to the Velop SSID `toob-5B7875`, which has no 6 GHz radio; it came up on 5 GHz channel 132 at −50 dBm. **That is a workaround, not the decision** — the Orbi is meant to serve all Wi-Fi, so the real fix is splitting its SSIDs per band or disabling 6 GHz.

  `~/.ssh/config` here still carries a working `ProxyJump pi1` route in a comment, because `pi1` was the one box that could see both. **Use it if the Mac ever lands on a band this machine cannot reach.**

- **Multi-node routing validation** ✓ — `just validate-routing` confirms `qwen2.5:1.5b` → Pi and `qwen2.5:7b` → beelink1; `mesh infer` output now includes a `served-by:` line showing the serving node; load-balancing across identical-model nodes is a future concern when a second GPU node joins
- **`just start-cluster` recipe** ✓ — starts coordinator + controller + all remote agents, then calls `auto-load-model` on every compute node; leaves mesh in a ready-to-use inference state
- **`just auto-load-model <node>`** ✓ — SSHes into node, detects GPU VRAM or CPU RAM, selects best-fit model, loads it with hardware-filtered fallback hints
- **Automatic model placement (coordinator side)** ✓ — `ModelLoadRequest.node_id` is now `Option<String>`; when absent the coordinator calls `select_node_for_model(mb)` and picks the node with the most headroom; `mesh load <model> <size>` works without `--node-id`; `just load-model` still passes explicit node for predictable placement

## Lighting — Deferred Improvements

- **Device availability tracking** ✓ (now working end-to-end, see **F-Lighting-UX**) — per-device `online` flag flows through to the dashboard (offline cards disabled; placeholders start offline) and a bridge-level `ZigbeeStatus` drives the offline banner. *2026-06-29:* this had been silently inert — z2m's `availability` feature was disabled (so offline was never published), and the agent's `<device>/get` poll re-stamped offline bulbs as `online: true` from z2m's cached state on every reconnect. Fixed by enabling `availability.enabled: true` in z2m and stamping state reports from a per-device availability map in `capabilities/zigbee`. **Still deferred (LLM side):** suppressing/marking offline devices in the LLM system prompt, and a distinct `device 'x' is currently offline` validation error instead of the generic unknown-target error.
- **`bridge/event` subscription** — Subscribe to `zigbee2mqtt/bridge/event` for real-time device join/leave announcements. Currently `bridge/devices` (retained) covers discovery on connect, but live pairing events require this topic. Low priority until live-pair UX is needed.
- **ZigbeeClient lifecycle hardening** — `connect()` spawns one event loop task internally and is safe via `OnceCell`. If multiple lighting nodes or dynamic reconnect logic is added, consider an explicit `shutdown()` signal and replacing `OnceCell<Arc<ZigbeeClient>>` with `ArcSwap<ZigbeeClient>` to allow reconnect without structural changes.
- ~~**Bounded Manual State Cache**~~ — obsolete: `last_manual_states` was deleted entirely in the F-Effects-2 legacy purge; nothing to bound.
- **Solar Dashboard Widget** — Add a compass and elevation widget to the Topology view to visualize the real-time solar vector.
- **Debounce map pruning** — completed debounce tasks leave a dead `AbortHandle` in the map until the same device fires again. Low impact (map stays small), but a periodic sweep or a completion callback could keep it clean in long-running deployments.
- **Distributed lighting capability** — the `capability-lighting` crate connects to an MQTT broker by address (`MQTT_HOST`/`MQTT_PORT`). Any node (e.g. beelink1) could run the lighting capability pointed at pi1's Mosquitto broker, saving the coordinator→pi1 LightCommand mesh hop when beelink1 is already serving the intent. Estimated saving: ~1–2ms LAN RTT. Not worth building until the Zigbee RF round-trip (~300–500ms) is no longer the dominant latency.
- **Room temperature slider — match the light-card style** — the room-level temperature slider (in the room card's colour/temp panel) should use the same warm→cool gradient temp-bar widget as the individual device cards (`buildTempBar` in `lightcontrols.js`), rather than the generic `buildSlider`. Aligns the room and device controls visually and in behaviour, consistent with how the room brightness slider already mirrors the device brightness slider.

- **Bulb power-cycle detection + UI indication** — when a bulb is physically switched off and back on at the wall, it reverts to its factory/last-power-on state (typically warm white full brightness), overriding any active effect or scene. The coordinator needs to detect this transition (a bulb reporting `on:true` with default state after having been `on:false` or `online:false`) and: (1) surface it visually on the device card (e.g. a "reverted" indicator or distinct icon state); (2) optionally re-apply the active effect/scene to that bulb automatically. Detection signal is already available via the `LightingUpdate` WS path — needs a heuristic to distinguish a genuine power-cycle revert from a normal user-on command.

- **Zigbee latency ceiling** — the observed ~300–500ms bulb switch time is inherent to the Zigbee protocol (RF transmission + bulb processing + optional ACK). The SLZB-06 is network-attached (Ethernet, <slzb-06-old>), so moving Z2M ownership to a different machine would not reduce this — the RF path is identical. Meaningful latency improvements would require: Zigbee direct binding (bypass Z2M for switch→bulb, not applicable to software commands), or migrating to Matter/Thread hardware (typically ~50–100ms).

- **Remove the dead device-card view in `lighting.js`** — `dashboard.js` calls `setRoomsActive()` unconditionally at startup with no reset, so `roomsActive` is permanently true and `lighting.js`'s device-card `render()` (and its sibling slider-patch path) always bails: it's unreachable. The lighting tab is exclusively the rooms view (`rooms.js`). Cleanup: delete the dead `render()`/device-card builders and the `roomsActive` flag from `lighting.js`, keeping only what the rooms view still imports (e.g. `buildLightControls`, `formatDeviceName`), and drop the now-unused `.light-card`-only grid styling. Surfaced while fixing the maximised rooms-view layout (the `#lighting-list` card grid only ever applied to this dead path).

## Phase 11 — Web Dashboard & Health Reporter (In Progress)

Full design spec: `plans/phase11-dashboard.md`
### Phase E — Error feed + diagnostic panel
### Phase F — Lighting OS. Full spec in `plans/phase11f-lighting.md`.

#### The Vision

> Everyone else built a light switch you can control from your phone. We're building a lighting system that understands what's happening in your home — including inside your AI cluster — and responds to it.

**Room layout context:** 3×3 grid of lights. Bottom row: 3 white-temperature-only bulbs. Main grid: 8 colour spots (4×2 arrangement). This asymmetry shapes how scenes, effects, and games are designed — colour commands must gracefully degrade to brightness-only on the CT bulbs.

**The innovations:**
1. **Telemetry Lighting** — the room is the dashboard. GPU inference running → subtle blue pulse on the desk lamp. Node offline → brief red flash. Model loading → soft green fade. No commercial system has ever tied infrastructure telemetry to ambient lighting because no commercial system runs AI inference in your home.
2. **Intent-First Adaptive Scenes** — "cozy" at 7am means something different than at 10pm. Scenes are prompts, not presets. The LLM resolves the intent using time of day, room state, and known devices.
3. **Temporal Scene Composer** — scenes that exist across time. A morning routine defined as a drag-and-drop timeline (warm red → cool white over 40 minutes); coordinator executes transitions as a background task.
4. **Reactive Graph** — plain-language automation rules. *"If no motion for 5 minutes after sunset, fade to 10% over 2 minutes."* LLM parses each rule once into a structured `{ trigger, action }` pair; coordinator evaluates triggers on every event. No YAML, no Home Assistant complexity.
5. **Presence-Weighted Circadian** — not just "shift colour temp with the sun" but per-room based on occupancy. Motion sensor active in the study at midnight → keep it cool and bright. Room empty → start wind-down regardless of global schedule.
6. **Photo Colour Picker** — a grab-box tool in the dashboard: load a photo (or in future, a live screen capture), drag a selection box over any region, and the average colour of that region is extracted client-side via Canvas API and sent to the selected lights as CIE XY. Useful for matching artwork, a sunset photo, or the palette of whatever is on screen.
7. **Light Games** — the 4×2 colour spot grid is a natural game board. Simon Says, Whack-a-Mole (yellow flash on a random bulb, tap before it goes out — speeds up each hit), Colour Match, Hot/Cold (motion-sensor treasure hunt), Disco Party, Strobe/Rave mode. Full game catalogue in F9.

**Future — Effects Engine (F9+):**
- **Solar / Sunset Engine** — coordinator uses device location (lat/lon) + the `sunrise` or `spa` Rust crate to derive exact sunrise/sunset times and solar elevation; drives a smooth colour-temperature curve matching the real sky throughout the day. Configurable per-group.
- **Hue Entertainment Fast Path** — MQTT round-trip (~100ms) is too slow for fluid effects. Philips' Entertainment API uses UDP streaming at ~50 Hz. A future `capability_effects` crate would open a UDP stream directly to the Zigbee coordinator (or a Hue bridge if one is ever added) for music sync, game sync, and reactive effects that feel instantaneous.
- **Screen / Monitor Sync** — screen capture (`scrap` or `xcap` Rust crate) → divide frame into regions → compute average colour per region → stream to the corresponding light in the grid. An Ambilight-style experience without the proprietary hardware. Requires the Hue Entertainment fast path (MQTT is too slow for 50 Hz updates).
  - **Phase C — Three.js 3D view**: Replace the hand-rolled SVG canvas with a **Three.js** scene (CDN importmap — no build step). An orthographic camera reproduces the current 2D floor-plan view exactly; a "3D" toggle button switches to a perspective camera + `OrbitControls` so the room can be spun and zoomed. Room geometry is a `THREE.Shape` polygon so non-rectangular rooms (L, T, etc.) are naturally supported. Openings are coloured wall patches; fixtures are emissive spheres whose brightness/colour tracks the live WS state. Prerequisites: add `width_m`, `depth_m`, `height_m` floats and optional `shape_vertices` JSON column to the `rooms` table (ALTER TABLE migration), and a UI to set them (numeric inputs in the room settings popover). Without dimensions the view defaults to a 4 × 4 × 2.5 m box. Rendering tasks: floor + ceiling quads, four extruded wall meshes with per-face UVs, opening cutouts as CSS colour patches (full boolean geometry holes deferred — hard in Three.js without BSP), fixture spheres with `PointLight` per bulb, ambient + directional sun light that tracks `SolarUpdate`. Canvas toggle preserves all placed bulbs and openings — no data reload needed. Target: 2D view is visually identical to the current SVG canvas; 3D adds spin/zoom and approximate room shape. Phase C replaces the SVG `<g>` layers entirely; the JS module (`layout.js`) is refactored but the REST API and data model are unchanged.
- **F7** — Switches / Input Devices. New `capability_switches` crate. Subscribes to Z2M button, remote, motion sensor, and contact sensor events. Emits `SwitchEvent { device_id, action }` to coordinator; coordinator broadcasts `DashboardEvent::SwitchEvent`. Dashboard: live switch activity feed. Foundation for the Reactive Graph.
- **F8** — Creative Features. Delivery order: (1) Telemetry Lighting effect (GPU activity → ambient pulse); (2) Photo Colour Picker (client-side Canvas API → CIE xy); (3) Intent-First Scenes (LLM resolves "cozy" to actual device states at runtime); (4) Temporal Composer (drag-and-drop scene timeline, coordinator executes transitions); (5) Reactive Graph (plain-language automation rules parsed by LLM into `{trigger, action}` pairs); (6) 2D Room Layout (SVG floor plan, builds on F-Rooms + F-Spatial).
- **F9** — Light Games. The bulb grid is a natural game board — game logic lives in the coordinator (Rust, deterministic, no browser needed). Each game is a coordinator-side state machine that sends `LightCommand` sequences; the dashboard renders a game UI overlay and relays player input via a new `POST /api/games/{game}/input` endpoint.
  - **Simon Says** (MVP) — coordinator picks a random bulb, flashes it a colour, player taps the matching card in the dashboard. Sequence grows by one each round. Lives: 3. High score persisted in SQLite.
  - **Whack-a-Mole** — coordinator lights a random bulb for 1.5 s (yellow flash). Player must tap it in the dashboard before it goes out. Miss = −1 life, hit = +1 point + speeds up by 50 ms. 3 lives, 60 s game. Bulbs turn red on miss, green on hit.
  - **Colour Match** — coordinator sets two bulbs to slightly different CIE xy values; player picks which bulb matches a reference swatch shown in the UI. Difficulty ramps by reducing the xy delta each round.
  - **Hot/Cold** — motion-sensor driven (requires F7). Coordinator picks a "treasure" room; player walks around, bulbs glow warmer (red) when closer, cooler (blue) when farther. Win = enter the correct room.
  - **Disco Party** — no player input. Intent-triggered ("start a disco!"). Coordinator runs a choreographed colour sweep loop across all bulbs using the Effects engine; stops on "stop the disco" intent or after a configurable duration.
  - **Strobe / Rave mode** — fast-path only (F10 prerequisite). Sub-100 ms colour cycling across the grid, tempo synced to a BPM set via intent ("strobe at 120 BPM").
  - **Engineering note**: each game is a `GameSession` struct spawned as a tokio task. `GameRegistry` (similar to effect handler map) stores active sessions keyed by game ID. Dashboard game overlay is a separate JS module (`games.js`) that subscribes to a new `DashboardEvent::GameState` WS event for render updates.
- **F10** — Effects Engine fast path. Prerequisite: evaluate SLZB-06 + Z2M latency floor. If viable: `capability_effects` crate with fast-path UDP for fluid effects at ~50 Hz. Screen sync via `getDisplayMedia` (browser API, no Rust needed for MVP) deferred until fast path confirmed.
### Phase G — Security panel
### Phase H — Polish, icons, desktop layout pass
### Deferred dashboard polish (raised post-C5, updated 2026-06-11) — open items
  **Deferred preferences improvements:**
  - Schema / key allow-list — any string accepted today; enforce at write boundary when key space stabilises.
  - `user_id` wired to auth token — currently hardcoded `"default"`; safe for single-user, must change before multi-user auth.
  - Multi-device live sync — `loadPrefs()` on page load is sufficient for single-user; real-time cross-device push needs a WS-pushed `PrefsUpdated` event.
  - `updated_at` / `version` columns — deferred until migration tooling exists.
  - Consistent key naming (`dashboard.mesh.order`, `dashboard.health.collapsed.<id>` etc.) — rename sweep is a separate commit with localStorage migration.
- **Room brightness/colour/temp controls (action bar)** — popover is correctly positioned above the action bar on desktop; mobile behaviour needs verification after the `position:fixed` + `getBoundingClientRect` approach was adopted. The centred-modal approach used for the ＋Add palette may be worth applying here too if offset issues surface on mobile.

- **＋Add palette (mobile)** — switched to a centred modal (`position:fixed; top/left:50%; translate(-50%,-50%)`) to escape the dynamic-viewport toolbar issue. The `collapsed` class was found to hide all content when the sidebar had been collapsed on desktop and then opened on mobile — fixed by removing `collapsed` on open. Monitor for any remaining edge cases.

A lightweight web interface embedded in the coordinator process (no separate service). Primary goal: **observable mesh** — operators can see the state of the cluster at a glance and drill into errors without SSHing into nodes.

### Core views

- **Topology** — live graph of connected nodes, their model assignments, and heartbeat latency; nodes colour-coded (green / amber / red) by health status.
- **Health timeline** — time-series strip per node showing CPU %, GPU %, RAM %, heartbeat jitter. Data sourced from the existing heartbeat `HardwareStatus` payloads; stored in a small ring buffer in the coordinator (no extra DB writes for MVP).
- **Error feed** — structured error log; whenever a node reports an error (inference failure, model load failure, Zigbee disconnect, etc.) an entry is created with: timestamp, node, error kind, severity.
- **Diagnostic panel** — clicking an error entry triggers the coordinator to request a log snapshot from the affected node (`DiagRequest` mesh message); the node responds with its last N lines of stderr/stdout and the web UI renders them inline. This avoids the operator having to SSH just to read a log.

### Model management UI

- Load / unload models on any ready node via button; mirrors `mesh load` / `mesh unload` CLI.
- Node capacity bars (VRAM / RAM) update live so the operator can see headroom before choosing a model.

### Tech choices (tentative)

- **HTTP server** — `axum` (already familiar in the Rust ecosystem; lightweight); single binary, no Node.js build step.
- **Real-time updates** — WebSocket endpoint (`/ws`) that streams `DashboardEvent` JSON; front-end subscribes and patches the DOM.
- **Front-end** — plain HTML + vanilla JS (no framework) for MVP; keeps build complexity at zero. A Svelte/React layer can be added later if the UI grows.
- **Auth** — dashboard protected by the same `MESH_AUTH_TOKEN`; pass as a Bearer token in the WebSocket upgrade or a session cookie set on first visit.

### Security panel (HMAC failure metrics)

Surface authentication anomalies in real time — the error feed alone is not enough once the cluster grows beyond two nodes.

**Coordinator-side counters (in-memory, per peer socket address):**

```rust
struct PeerSecurityStats {
    invalid_signature: u64,   // HMAC mismatch — bad key or tampering
    stale_frame: u64,          // timestamp skew > 30 s — likely clock drift
    downgrade_attempt: u64,    // plain MeshMessage JSON after auth — old binary or probe
    last_event_ts: u64,        // Unix seconds of most-recent incident
}
```

Keyed by `SocketAddr`; evicted when the connection closes. Incremented in the existing `FrameVerifyError` match arms in `coordinator/src/server.rs`.

**New wire messages (future):**

- `AdminMessage::RequestSecurityMetrics` → `SecurityMetrics(Vec<PeerReport>)` — CLI/dashboard polls on demand.
- `DashboardEvent::SecurityIncident { peer, kind, ts }` — pushed over the WebSocket on every HMAC rejection so the dashboard error feed updates without polling.

**Dashboard security panel:**

- Table: peer IP, node name (if registered), failure kind, count, last seen.
- Stale-frame rows highlighted amber with a "check NTP" tooltip.
- Downgrade-attempt rows highlighted red — indicates a node running an old binary or an active probe.
- Row clears automatically when the peer's connection closes cleanly (expected reconnect) or stays for the session if the connection was forcibly dropped (anomaly).

**CLI:**

```
mesh security-report        # one-shot snapshot of current failure counts
```

### Deferred / stretch

- Alert rules (e.g., node offline > 60s → webhook / email).
- Historical inference latency per model.
- Live intent log (query, routed-to node, latency, response preview).
- Mobile-friendly layout.
- ~~**beelink1 BIOS — locate Wake on LAN setting**~~ — done 2026-06-11: WoL located and disabled alongside the fTPM re-disable; node stable.

## Phase 11.7 — REAPER DAW Integration (2026-06-14) — remaining work
- ◐ **"Set up room" tile (Jon, 28 Nov 2026)** — the process worked by hand that night (amp, mic and
  interface to a good level and tone before a song) as a tile on the REAPER page. Done: the rules
  and tests (`coordinator/src/room_setup/mod.rs`, both layouts: through the amp, or guitar and
  voice straight into the Scarlett Solo), the measuring script that runs inside REAPER
  (`measure.lua`, checked against the Python on that night's takes), and the hand tool
  (`scripts/reaper/room_listen.py`). Still to do, in order:
  1. HTTP endpoints (`/api/reaper/room`: start, listen, skip) that run the goes through
     `run_reaper_lua` (make it `pub(crate)`) and keep the session in preferences.
  2. The tile and its screens in `reaper.js`: layout stage, tick boxes, Listen, findings.
  3. A voice tool for "listen again" and "next".
  4. Prove the straight-in layout's advice on a real take: its thresholds came from the amp layout.
  5. Tell a held note from a ring while someone is playing (today a ring is only looked for in the
     silence go). A played note showed as a 20 to 28 dB line in every guitar go.
- ○ **"Practice a song" tile (Jon, 28 Nov 2026)** — he plays and sings a song and the tile says how
  it went: tempo (rushing, dragging, where it drifts), singing and guitar, as constructive criticism
  that helps the player improve. Not started. Builds on the Set up room tile's measuring inside
  REAPER. Open: what the take is measured against (the click, a reference recording, the chords),
  and how singing and guitar are told apart on one take.
  **A BPM and pitch meter on the tile (Jon, 28 Nov):** after a take it shows the tempo through the
  take and how far each string sits from pitch, in cents. First cut by hand on Angeles:
  `scripts/reaper/take_analyse.py` (tempo and tuning in 15 second windows, read from the pickup
  track). Found doing it: with the guitar on the jack and the mic on Input 2, the pickup track is
  the guitar alone, which answers telling guitar from voice; the tempo reading is rough on dense
  fingerpicking and good on strumming; it caught a flat D string on three takes running. To do:
  port it to the measuring inside REAPER, and show it against the click's tempo.
  **What he asks for by voice, from a real night of it (28 Nov):** `scripts/reaper/session-2026-11-28/README.md`
  lists every ask of the Angeles session, what it had to do and how it was done (record, stop and analyse, bin
  it, lose the false starts, sing-to backing with sync beeps, line up an overdub, pitch of the voice, remix
  asks, put it on the iPad), with the two mix scripts as they ran. The voice tools and this tile are built from
  that list. He records live, guitar and voice together; the tools never tune the voice.
  **The commands to build (Jon, 28 Nov: "let's make sure we have the rich API commands ready"):** the same
  README ends with the twelve commands that make one ask one call (`session_record`, `session_stop`,
  `take_analyse`, `take_trim`, `take_bin`, `level_test`, `backing_make`, `overdub_align`, `voice_pitch`,
  `mix_publish`, `project_reset`, `reaper_unblock`), against the 16 low-level tools there today. Not built.
- ○ **"Chords in the scale" tile (Jon, 28 Nov 2026)** — pick a key and a scale and see the chords
  that belong to it, grouped, "so a user can see what they can do": learning the scales through
  chords. Not only the major scales: the scale is chosen, and chords from outside it can be mixed
  in. Not started. Open: which scales and modes first, and whether it plays the chords.
- ✗ **`reaper_save_project` under a name leaves REAPER on the old project** — `Main_SaveProjectEx`
  writes the file but the open project stays unsaved (seen 28 Nov). The fix that worked by hand:
  follow it with `Main_openProject('noprompt:' .. path)`. Also save outside OneDrive: REAPER's
  default media folder is in OneDrive, which took a take "offline" mid-render.
- ✗ **The agent on omnibook1 cannot reach REAPER's web control** — `REAPER_HOST=127.0.0.1` stopped
  working when WSL left mirrored networking (1 Sept). So `reaper_transport`, `reaper_action` and the
  dashboard's online badge are dead from that node; the Lua daemon is unaffected. Fix: send
  transport through the daemon (`Main_OnCommand`), or point the agent at the Windows host.
- ◐ REAPER on macOS — code is macOS-ready (`default_scripts_dir()` resolves
  `~/Library/Application Support/REAPER/Scripts` on macOS, `/mnt/c/...` on WSL2); full
  provisioning (install script + node setup + testing) still pending the Mac mini (~end Jul 2026).
- ◐ Multi-REAPER instances — route intents to a specific REAPER node once more than one
  exists (e.g. omnibook1 + Mac mini). Registry side is ready (`nodes_with_feature` returns all
  matching nodes); intent routing currently grabs the **first connected** REAPER node (the
  `extend this to a policy` comment in `intent.rs` is the only code concession). Needs: a target
  (explicit `node` arg + an active/default instance, since small models can't reliably infer it
  from the utterance), a **per-tool** selection policy (most intents hit one instance, a few like
  "stop all" fan out), disambiguation when none is specified, and per-instance status keyed by
  node ID in the poller + dashboard panel. Parked until a second REAPER box exists — gated on the
  same Mac mini as the macOS work. Full design notes: `docs/reaper.md` (Deferred).
- ◐ Plugin stack + FX automation — curated free-first third-party plugin list (vocal + guitar
  tracking weighted: Analog Obsession, TDR Nova, Valhalla Supermassive, Youlean, …) plus a generic
  FX-control tool layer. No plugin exposes its own API — control is uniformly via REAPER's
  `TrackFX_*` ReaScript functions, so it extends the existing structured-tool pattern. Must guard
  against FX index drift (resolve by name in the coordinator, never trust raw LLM indices),
  `AddByName` format-prefix instability across OS, and lazy param-map init. Melodyne is **not**
  automatable by us (offline/ARA). Plugin install is manual (Windows-side, not automated).
  Execution is **incremental, free-first, one plugin at a time**, and every slice must be
  verifiable **without recording audio** (insert + read-back) since the studio isn't built yet.
  First target: **Valhalla Supermassive** (free reverb — famous named presets, the cleanest demo).
  - Slice 1 — `reaper_add_fx` (◐ code + unit tests done; pending live verification): inserts an
    FX by name on a named track, matching the bare product name (no `VST:`/`VST3:` prefix) and
    reporting unresolved plugins instead of a silent no-op. Verify with **Valhalla Supermassive**
    (a VST that resolves by bare name). **Note:** stock **ReaVerbate** is *not* a safe control —
    it's a JSFX and does **not** resolve via `TrackFX_AddByName` by bare name (JS plugins need a
    different name form), so don't use it as the "always installed" fallback.
  - Slice 2 — `reaper_list_fx` + `reaper_list_fx_params` (◐ code + unit tests done; pending live
    verification): discovery. `reaper_list_fx` walks a track's chain returning name + 1-based slot
    (+ bypass flag); `reaper_list_fx_params` resolves the FX by name match (never a raw index) and
    lists each param's name, formatted value, and raw 0–1 value. Running `reaper_list_fx_params` on
    Supermassive answers the open question of whether its modes are REAPER presets (→ `SetPreset`)
    or internal params — if a "mode" param appears, they're params; if not, they're presets.
  - Slice 3 — `reaper_set_fx_preset` + a small curated preset/mode catalog: the "make it
    spacious" payoff.
  - Later — `reaper_set_fx_param` / `reaper_get_fx_param`, `reaper_bypass_fx`, then the next free
    plugin (TDR Nova / Analog Obsession).

  Full list, pricing, install steps, and per-plugin automation: `docs/reaper-plugins.md`.

## Mastering — a master chain for finished songs (Proposed 2026-09-10)

Jon's ask, and it sits deliberately **after** Phase 11.7's per-track FX work
rather than inside it: that layer puts a reverb on a vocal, this one is the last
stage on the whole mix — the 2-bus. Same mechanism (`TrackFX_*` via ReaScript,
resolve by name never by index), different job.

**What it would cover.** A named master chain on REAPER's master track, built and
recalled by intent: corrective EQ, glue compression, a limiter, and a loudness
meter reading the result. **Youlean and TDR Nova are already on the curated
plugin list** in `docs/reaper-plugins.md` — Youlean *is* a loudness meter, so the
measurement half of this needs no new plugin choices, only the automation.

**The obvious tools, all free, all named there or adjacent:** TDR Nova for
dynamic EQ, Youlean Loudness Meter for LUFS/true-peak readout, and a limiter
still to pick — REAPER's stock ReaLimit is the zero-install option and worth
trying before adding a dependency.

**Loudness targets are the one thing worth writing down, because they are the
only objective part of mastering.** Streaming services normalise on playback, so
mastering far past their target buys nothing but lost dynamics. Confirm current
figures before coding against them rather than trusting this line: roughly
**−14 LUFS integrated for Spotify and YouTube, −16 for Apple Music**, with true
peak kept at or under **−1 dBTP** so lossy encoders do not clip on decode.

**Analyse the audio directly with FFTs — Jon's steer, 2026-09-10, and it is the
better half of this item.** It removes the dependency that made the rest awkward:
a rendered WAV can be analysed in Rust with no plugin, no ReaScript and no REAPER
running at all. The chain-building above becomes the *acting* half; this is the
*seeing* half, and it can be built and tested first, against files that already
exist.

**What it measures, and why each choice matters.**

- **Long-term average spectrum, not one big FFT.** Welch's method — overlapping
  Hann-windowed frames, magnitudes averaged across the song. A single transform
  over a whole track answers a question nobody asked; the window matters because
  an unwindowed frame leaks energy across bins and smears exactly the tonal
  balance being measured.
- **Banded to 1/3-octave before anything is compared.** Raw bins are too fine and
  too noisy to read, and they do not match how tonal balance is actually judged.
  Third-octave is the convention for this and turns a spectrum into about thirty
  numbers a model or a human can reason about.
- **Loudness-normalise both sides first, or the comparison is about volume rather
  than tone** — the single easiest way to get a confident, meaningless answer out
  of a reference match.
- **LUFS and true peak from the same render**, per ITU-R BS.1770 (K-weighting,
  gated integration; true peak with 4× oversampling). Worth taking a crate rather
  than hand-rolling — the gating rules are fiddly and getting them subtly wrong
  produces numbers that look plausible.

**The payoff is a claim that is objective and actionable**: *"200–400 Hz is 4 dB
hotter than the reference, the top end above 8 kHz is 2 dB shy, and you are at
−11 LUFS against a −14 target."* That is a real finding about a mix, arrived at
without ears, and it is the kind of thing worth handing to an LLM to turn into a
suggested EQ move that the chain half then applies.

**Crates, none of which are in the tree yet:** `rustfft` for the transform,
`hound` for WAV in (or `symphonia` if anything other than WAV needs reading), and
an `ebur128` binding for loudness. **`capabilities/audio` already exists but is
Bluetooth-only** — no DSP dependencies at all — so this is a new module in that
crate rather than a new capability.

**What it still cannot do, and this is the honest bit.** It can say a master is
*different* from a reference and by how much. It cannot say it is *good*. Every
number above is a comparison, and the target is a choice — so this narrows
Jon's judgement down to something worth listening for, rather than replacing it.

**It also sidesteps the constraint that shaped the rest of the plan.** Phase 11.7
requires each slice be verifiable without recording audio, because the studio is
not built. Analysis needs no studio at all: point it at an existing bounce and
the whole path is testable today, with a synthesised tone as a unit-test fixture
where the right answer is known in advance.

**Open, and Jon's calls rather than defaults:** whether this targets his own
songs specifically (a small set, where a hand-tuned chain recalled by name beats
anything generic) or is meant to be reusable; whether a reference-track workflow
is wanted (match a target song's spectrum and loudness) or is scope creep; and
whether the mesh should ever *render* a master, which is a long CPU job on
whichever node owns REAPER.

**Depends on:** the *chain* half waits on Phase 11.7's Slice 1/2 landing live
verification — both are code-complete and unverified, and the FX-by-name
resolution they prove is what a master chain is built on. **The analysis half
depends on nothing** and is the sensible first slice: it needs no REAPER, no
plugin and no studio, and it is the part that tells you whether the chain did
anything worth doing.

## Phase 11.8 — Multi-Device Home + Room-Centric Control (Plan ratified 2026-07-03 — executing)

> **Still open, needs Jon physically present (destructive/hardware-in-hand):**
> - Pull a sensor's battery (or temporarily lower z2m's
>   `availability.passive.timeout` instead of waiting ~25h) → confirm the
>   card dims to offline with readings intact.
> - Delete a sensor from the dashboard → confirm it actually leaves the
>   Zigbee network (re-pairing required to bring it back, not just a
>   vanished registry row) — the unpair-on-delete path only has a mocked
>   connection test so far.

> **Answered 2026-08-30 — and the question was the wrong shape.** A fixed
> step of any size is wrong for a dial, because the dial reports how far it
> was turned and that figure scales with rotation speed. Measured off the
> real device: the Hue Tap Dial's own `action_step_size` runs 8, 14, 20 …
> 208 (8 + 6n), so **one detent is 8** of 254, with a 0.04 s transition.
> Bindings now use `brightness_step_relative`, which takes its magnitude
> from the dial itself; the binding's `step_delta` only sets direction and
> a fallback. That also fixed the jitter Jon reported, which came from
> computing an absolute target against a snapshot a bulb's delayed report
> keeps rolling back. Full record in [`HISTORY.md`](HISTORY.md).

> **Room-scanning research → deferred (2026-07-06)** — the actual original
> ask ("a proper scan of the room, like Apple do when they scan your
> face") needed real research before any code: full findings, what was
> tried and rejected, and the planned integration shape are all in
> `plans/roomplan-ios-scan.md`. Short version: no automatic/AR-assisted
> scanning path exists for the Samsung S22 (Android, no LiDAR) that beats
> manual measurement — confirmed even Magicplan, a leading commercial
> room-scanning app, falls back to plain tap-corners-on-a-grid for
> non-LiDAR Android devices. The iPad Pro (M5) does have a LiDAR Scanner
> (confirmed from Apple's own spec page) and could run Apple's real
> RoomPlan API — but only as a native iPadOS/Swift app, which is a hard
> platform requirement (Xcode/macOS-only, no route from this project's
> Linux dev environment) rather than something buildable/verifiable the
> way everything else in this project has been so far. **Deferred until
> Jon's new Mac Studio is unboxed and set up** — plan doc has the intended
> shape (RoomPlan capture → post wall dimensions/openings straight into
> the existing `rooms`/`openings` REST API, syncing to every device via
> the shared coordinator database same as everything else) ready to pick
> up at that point.

### Concrete steps — not yet built

- **When blinds land** (`capability-blinds`, Z2M `cover`): join the *generalised*
  room model, not the lighting-specific path. New `cover` widget (position + tilt).
  Good moment to replace raw feature strings (`"lighting"`, `"reaper"`, soon
  `"cover"`/`"climate"`) with a feature **enum** — there'll finally be enough
  variants (`nodes_with_feature` / `node_has_feature` / capability registration)
  to justify the type safety. Premature while only lighting exists.

- **Defer the full room-centric view** until a second device type exists to justify
  it; until then don't over-invest in per-domain navigation a room view will
  replace.

## OpenAI API — Per-Key Auth, Usage Attribution & Rate Limiting (Next)

The third productization step (`an internal productization plan` item 3): one
shared mesh token is fine at home, but a client site needs per-user/team API
keys, per-key usage accounting, and per-key rate limits. This is the feature
that produces the monthly "here's what each team used, and what it saved you
versus cloud pricing" report — the ongoing-value justification.

Design sketch:

- **`api_keys` SQLite table** (registry DB): `key_hash` (SHA-256 — never store
  the raw key), `label` ("finance-team"), `created_ms`, `revoked` flag,
  optional `rate_limit_per_min`. Keys minted/revoked via new dashboard
  Security-tab UI + `/api/keys` CRUD (mesh-token-auth only, like every
  existing `/api/*` route).
- **/v1 auth resolution order**: mesh token (admin, as today) → `api_keys`
  lookup by hash. The resolved key label rides the request for attribution.
- **`usage_log` table**: `ts_ms`, `key_label`, `model`, `prompt_tokens`,
  `completion_tokens`, `duration_ms`, `served_by` (node / cloud), `stream`.
  Written once per completed request (terminal result / finish chunk) —
  both /v1 paths already have every field in hand.
- **Rate limiting**: fixed-window per key (requests/min) checked at the top of
  `chat_completions`; over-limit → the existing 429 `rate_limit_error`
  envelope. No token-bucket sophistication until a client needs it. Optional
  per-key token ceiling per calendar month alongside it (same check site,
  reads `usage_log`) — the "no runaway spend" guarantee in the pitch.
- **Reporting**: `GET /api/usage?from=&to=` aggregates per key/model/day;
  dashboard panel later — CSV/JSON export first (the monthly PDF is generated
  off-mesh). Include a cloud-equivalent-cost column (tokens × configurable
  per-model cloud price) for the money-saved line.
- **Non-goals for this phase**: multi-tenancy isolation (all keys see all
  models), per-key model allowlists, OAuth — all deferred until a real client
  asks.

## Phase 11.9 — Frame TV Art Display (design ratified 2026-07-05)

Local, subscription-free replacement for Samsung's Art Store on a QE32LS03C
Frame TV: a Pi Zero 2 W hidden in an in-wall recess feeds the TV a fullscreen
HDMI slideshow sourced from public-domain art collections (WikiArt,
Rijksmuseum, The Met, Unsplash), driven by ai-mesh — the TV's own Art Mode /
SmartThings / cloud features are never engaged; the TV is a dumb HDMI panel
with a local WebSocket remote-control channel for input-switch/power only.

Full design + hardware/electrical notes: `plans/frame-tv-art-display.md`.
Hands-on provisioning guide (once the recess/socket work is done):
`docs/frame-tv-setup.md`.

New domain, same shape as every other one in this mesh: a `capability-art`
crate (mirrors `capability-reaper` — drives an external process rather than
Zigbee/MQTT) + a coordinator `api/art.rs` module, following the existing
domain-module recipe. Automation triggers (occupancy, ambient light,
time-of-day) are deliberately just new *consumers* of the sensor pipeline
already shipped in Phase 11.8 (the SNZB-03P R2 motion sensors already report
both occupancy and illuminance) rather than new infrastructure — sequenced
last, after the basic slideshow works reliably on its own.

> **2026-07-06 — v1 slice built and verified end to end, ahead of the
> electrician.** The recess isn't booked yet, so development started early
> on a spare Pi 4 with the TV on a stand instead of waiting — same aarch64
> target and mesh code either way. Shipped: `WIRE_VERSION` 9
> (`MeshMessage::ArtShow`/`ArtStatus`), the `capability-art` crate (fetches
> an image, shells out to `fbi` via `sudo -n`, reports status), the `art`
> node feature flag, and coordinator `POST /api/art/show` /
> `GET /api/art/status`. Deliberately minimal — one image, no catalogue or
> rotation yet. Viewer choice took two corrections against the real
> hardware (`pi2`, <pi2>): `feh` doesn't work on Lite (no X server);
> `mpv --vo=drm` works but Debian's package drags in a 600 MB GTK/X11 stack
> as unused dependencies, so `fbi` (a handful of small packages, writes
> straight to `/dev/fb0`) replaced it — which itself needed a
> `vc4-fkms-v3d`/`hdmi_force_hotplug=1` config change and running via
> `sudo -n` (VT control needs real root) to actually work; both are now
> automated in `scripts/install-node-linux.sh` for the next node. Live
> end-to-end test against the running coordinator: `POST /api/art/show`
> correctly spawned `fbi` on `pi2`, and a second call correctly killed and
> replaced it (exactly one `fbi` process throughout, confirmed via
> `pgrep`) — the whole coordinator → mesh → node → framebuffer chain is
> proven, just with no TV plugged into the HDMI port yet to see it.
>
> **Same day — on-the-fly slideshow shipped and deployed to pi1.** Rather
> than build the batch catalogue/ingest pipeline from plan §5 first, added
> `POST /api/art/search {query, interval_secs?}` — searches the Met
> Museum's Open Access API live (no local catalogue, no API key needed),
> keeps only public-domain results with a usable image, optionally asks
> whatever local LLM is Ready to pick and order the best subset (falls back
> to the raw Met order if no model's ready, the call errors, or its reply
> doesn't parse — a 20s-max nice-to-have, not a dependency), shows the
> first result, and auto-advances through the rest on a timer (default
> 30s/floor 5s) until superseded by a new search. `POST /api/art/next` and
> `GET /api/art/current` round it out. No new wire message needed — next/
> auto-advance just resends the existing `ArtShow`, so `ArtNext` stays
> unbuilt as originally planned. Deliberately kept off the LLM's critical
> path for anything else: curation is capped to 20s (well under
> `dispatch_local_inference`'s shared 150s ceiling) and only runs once per
> search, not on every rotation tick — the agent's existing one-inference-
> per-node semaphore means a real voice/chat command could still queue
> briefly behind it if they land on the same node at the same moment, but
> never for long. Live-tested against the real coordinator + Met API + the
> actually-Ready `llama3.2:1b` on pi1: searching "Leonardo da Vinci" found
> 8 public-domain candidates, got a real LLM-curated order, displayed
> correctly on `pi2`, and both manual `/next` and the 20s auto-advance
> timer advanced the rotation correctly (one `fbi` process maintained
> throughout every transition). Next: wire up the TV.

**Added idea (2026-07-05):** voice/chat browsing — "show me some Monet",
"show the collection in date order" — via a new `art_show` intent tool
copying Phase C's `get_climate` pattern exactly (coordinator answers/acts
from its own catalogue, no node round-trip for the query itself). Needs
per-image metadata (artist/year/movement) captured at ingest, already
planned in the art-pipeline step for this reason. Arguably the strongest
showcase yet for this project's actual differentiator — "talk to your
house, and it never leaves your house."

Blocking on: electrician-designed recess + socket (wall has
tanking/shower on the other side — flagged explicitly in the plan as
needing a qualified Part P registered electrician, not a DIY job).

> **2026-07-08 — hardware decision reversed: the Pi 4 stays permanently,
> no move to a Pi Zero 2 W.** The behind-TV node is becoming the mesh's
> audio-output workhorse too (HDMI audio to the soundbar, see
> `plans/audio-output-integration.md`), a job the Zero can't do. See the
> superseded notes in `plans/frame-tv-art-display.md` and
> `docs/frame-tv-setup.md`.

## Hardware Decoupling — Investigation Queued (2026-07-06)

Jon's question: how best to decouple this project from specific hardware —
e.g. if someone wanted a different Zigbee antenna/dongle. Held for a
dedicated conversation rather than a quick answer, since it's an
architecture question, not a bug/feature ask. Starting point for that
discussion, from a first look at the code:

- **Zigbee already looks mostly decoupled.** `capability-zigbee` only ever
  talks MQTT to zigbee2mqtt (`MQTT_HOST`/`MQTT_PORT`) — it has no idea what
  radio z2m is fronting. z2m itself is the actual hardware-abstraction
  layer here and already supports a wide range of coordinator adapters
  (the SLZB-06 currently in use, ConBee II, Sonoff dongles, TI CC253x/
  CC2652, Silicon Labs EFR32MG21, etc.). Swapping the physical dongle/
  antenna looks like it would only ever touch z2m's own
  `configuration.yaml` (adapter type + serial/network port — the exact
  thing already hand-edited once before, see
  `project_zigbee_bridge_stale_ip` memory) and never `capability-zigbee`
  or coordinator code.
- Worth checking during the real discussion: whether the same
  domain-module boundary (capability crate ↔ `MeshMessage` protocol ↔
  coordinator) holds up as cleanly for the *other* hardware-coupled
  pieces of this project — inference hardware/GPU vendor
  (`capability-llm`/llama.cpp), and REAPER (`capability-reaper`, already
  process-based rather than hardware-based) — or whether "decouple
  hardware" actually means something more specific that didn't come up
  in the first pass.

## Backlog — Lighting subsystem review (2026-07-10) — open items
Genuinely open items from this review, not acted on:

- **`EffectRunner` doesn't check device online/offline status at all**
  (`runner.rs:475-497` builds each tick's bulb list from every device_id
  in the room regardless of `LightStateReport.online`). Confirmed the gap
  is real; didn't verify what actually happens downstream when a command
  goes to an offline device (z2m may silently drop it, may queue it) —
  worth checking live before deciding whether this needs a fix or is
  already harmless in practice.
- **No other effect shares Snake's stale-cache bug** — checked every
  effect file; only `snake.rs` caches an ordering. Aurora and the rest
  recompute fresh each tick. Nothing else needed the same fix.
- **`group_light_command`** (the HTTP endpoint for a raw z2m group, not
  an individual device) still doesn't exclude group members from an
  active effect — scoped out of today's fix since resolving "which room
  a group's members belong to" needs more thought than the single-device
  case. Same bug class, smaller/rarer blast radius.
- **`dispatch_light_command`/`dispatch_tool`/`handle_intent` are growing a
  long, repeated parameter list** (`registry`, `connections`,
  `pending_intents`, `device_states`, `sensor_states`, `dashboard`, ...),
  already needing `#[allow(clippy::too_many_arguments)]`. Bundling these
  into one `IntentExecutionContext`-style struct would be reasonable, but
  premature today — nothing is actually painful yet, just long signatures.
  Trigger for actually doing it: the next time a *new* piece of
  coordinator state needs threading through this same call chain, bundle
  instead of adding parameter #7.

## Backlog — Third-party review sweep (2026-07-09)

Several AI-generated reviews (Copilot, Bing, Gemini) were run against the repo
in one session and checked claim-by-claim against the actual code — most
turned out to already be solved, based on a stale/earlier snapshot, or
architecturally misinformed (see the audit tables in that session's
conversation for the full per-claim verdicts). The items below are the
genuine, still-open findings worth keeping — not urgent enough to act on
immediately, but real. Confirmed-real bugs from the same sweep were fixed
same-day: the audio playback ack-loop (`AudioPlayResult`), `free_port()`
process-ownership check, the dead `scene_load` intent tool now wired to the
real scene system with server-side effect-cancel/reactivate, and the
Frame TV art-display fullscreen/User-Agent fixes.
- **Agent reconnect has no backoff** — fixed 5s retry on every disconnect
  (`agent/src/main.rs`), flagged repeatedly across reviews. Real, but
  changes reconnect/failure semantics on a live mesh — wants deliberate
  design + testing, not a drive-by fix.
- **No cross-field effect-parameter validation** — JSON-Schema validation
  is already centralized and works (`coordinator/src/http/api/effects.rs`),
  but nothing validates relationships between fields (e.g. Snake's `length`
  vs. the room's actual bulb count). Runtime already clamps gracefully
  (no crash), so this is a UX gap, not a reliability one.
- **`EffectRunner` is one task, ticking rooms sequentially** — a slow
  effect's tick can delay other rooms' ticks in the same pass. No
  per-room/per-effect task concurrency exists. Real, but a genuine
  architecture change to a system driving physical lights — needs testing
  against real hardware before changing.
- **Cadence-drift EWMA is observability-only by design** — logs a warning,
  never corrects. Confirmed intentional (module doc says so explicitly),
  not an oversight — revisit only if drift becomes an actual nuisance.
- **Registry is 100% raw `rusqlite` SQL, no typed query builder** — ~30+
  call sites across 5 files. Real, but a large mechanical migration
  (Diesel/sqlx) that needs a deliberate decision, not urgent.
- **`Connections` map is `Mutex<HashMap>`, not `DashMap`** — true, but no
  evidence of actual lock contention at this mesh's scale (a handful of
  nodes). Low value; skip unless real contention shows up.
- **mDNS discovery falls back to `127.0.0.1:9000` silently** when
  `COORDINATOR_IP` is unset and discovery times out. Risky for a
  multi-node cluster in theory, but pi1's own co-located agent currently
  relies on exactly this fallback — changing it needs care so it doesn't
  break that setup.
- **NSSM `STOP_PENDING` on Windows nodes** — documented manual
  `taskkill` workaround only, no watchdog/auto-recovery. Can't build or
  test this without hands-on access to a Windows box.
- **Cloud gateway has no per-provider latency/success-rate metrics** in
  the dashboard — the underlying error handling/fallback logic itself is
  already solid and well-tested (`coordinator/src/cloud.rs`); this would
  just be a nice-to-have observability panel.
- **Coordinator state file has no version field** — low urgency: it's
  parsed key-by-key (`coordinator/src/state.rs`), so unknown/missing keys
  are already forward/backward compatible without one. Would only help
  external tooling detect drift.
- **No health metrics**: queue depth per room, per-command-type latency,
  reconnect attempts per node — none of this instrumentation exists
  today. New work, not a bug fix; worth doing only if a real metrics
  dashboard is wanted.
- **Traceability gap**: light commands sent via the dashboard's direct
  click path don't carry a `request_id` through to a device-side ack,
  unlike the TTS/audio-play/scene-recall/intent paths, which all thread
  one through the `pending_intents` mechanism.
- **Windows Fast Startup cold-boot issue** — still open, separate from
  the fTPM/Pluton crash-storm fix (which resolved a different symptom).
  See `handover.md` item 29.

## Bluetooth Device Management — Per-Device Unpair, Live Status & Room Indicators — follow-ups queued, not yet built
**Follow-ups queued, not yet built:**
- **Full Bluetooth playback control** — volume up/down and mute, not just
  pair/unpair. No wire messages or `bluetooth.rs` functions for this exist
  yet (today's surface is scan/pair/unpair/clear-cache only); would need a
  `BluetoothVolumeRequest`-style message and a `pactl set-sink-volume`/
  `set-sink-mute` call against the resolved sink name.
- **Nudge room assignment right after a successful pair** — the Zigbee
  light-pairing flow already does this (`pairFeedRoomPrompt` in
  `devices.js`: "Paired: X ✓ — assign to room: [dropdown]"). Bluetooth
  pairing has no equivalent, which is exactly why a freshly-paired speaker
  shows no room-card badge and no room in its paired-status label until
  someone separately uses the AV row's "+ add to room" dropdown — not a
  bug, but a real gap in prompting for the second step.
- **Room card mic icon** — the notable-badge row now shows a 🔊 badge for
  an assigned Bluetooth speaker; the voice puck (`/api/av-devices`' `puck`
  entry, room-bound via the `av-room:puck` preference) has no equivalent
  icon yet. Same mechanism, just needs its own badge alongside the speaker
  one in `renderRoomCard`.
- **Coordinator-restart resync** — concrete fix for the documented
  blind-spot (a coordinator restart loses `bluetooth_status` until the next
  actual connect/disconnect): have the coordinator ask every connected
  audio-capable node to report its current paired-device status once, right
  after that node's connection is (re-)established, instead of waiting
  passively for the next change. Small — one new request/response message
  pair, no change to the existing push-on-change semantics.

## Per-Node Comms Peripherals View (Proposed 2026-07-12)

Today the dashboard's Bluetooth/HDMI controls only exist on the AV-device
rows for whichever node has `Feature::Audio` (pi2). The ask: every node's
comms peripherals — Bluetooth, Wi-Fi, HDMI — visible and manageable the same
way, not just the one node that happens to run audio today. Needs a design
pass before building: what's the inventory model for a peripheral that
isn't a playback sink (e.g. a node's Wi-Fi link quality, or an HDMI output
with no audio capability), whether this lives in the existing Devices tab's
AV section or becomes its own per-node panel, and how much of
`buildAvRoomAssignments`/`buildBluetoothScanControls` generalizes versus
needs a parallel per-peripheral-type implementation.

## Text-to-Speech Node Placement (Proposed 2026-07-12)

TTS currently runs wherever it's invoked rather than being steered to the
fastest available node. Move it to run on whichever node has the most
headroom (mirroring `coordinator/src/scheduler.rs`'s existing model-inference
node-selection logic) instead of a fixed/default placement. Needs the actual
current placement mechanism identified first (voice pipeline config,
`capability-voice`) before deciding whether this reuses the scheduler as-is
or needs its own lighter-weight selection.

## Static vs Portable Device Placement Toggle (Proposed 2026-07-12)

Idea: a single-click toggle per device — "static" (fixed in place, can be
positioned on the room floor plan in `layout.js`) vs "portable" (moves
around, coordinates in a room don't make sense to set). Portable devices
would be excluded from the floor-plan placement UI entirely rather than
showing a meaningless fixed position. Needs a `RoomRecord`/device-position
schema decision (new column? reuse of the existing light-position table
with a null position meaning "portable"?) before implementation.

## Reusable crates, open source (Proposed 2026-10-05)

**Jon wants parts of the code broken out into separate, reusable libraries and
published under an open-source licence.** In Rust these are crates, published on
crates.io.

**Where it started from:** the repo was MIT (`LICENSE`, Jonathan Comley
2026) and already a Cargo workspace, so each piece was a crate already. What is
missing is the separation: no member's `Cargo.toml` has `license`,
`description` or `repository`, and the members depend on each other by path.

**Candidates, each one only if it stands without the mesh:**
- **The AI provider rotation** (`coordinator/src/cloud.rs`): one
  OpenAI-compatible client across Groq, OpenRouter, Mistral, Gemini, Anthropic
  and OpenAI, free before paid, resting a provider that runs out. Needs the
  `Registry` preference reads pulled out behind a small config type first.
- **The eBay client** (`ebay/`): Browse API search, item lookup, schedules and
  diffs.
- **The SSE reader** in `shared`.
- **The capability crates** (`capabilities/*`), if `capability-core`'s trait is
  worth offering as a plug-in interface in its own right.

**Per crate:** remove any dependency on `shared` or `coordinator`, fill in
`license = "MIT"`, `description` and `repository`, give it a README with an
example, and check with `cargo publish --dry-run` before publishing.

**Decided 2026-10-05 (Jon):**
- **Publish to crates.io.** The GitHub repo is already public; crates.io is
  what makes a crate usable from one line in someone else's `Cargo.toml`.
- **The AI provider rotation goes first** ("the ai rotation would make a good
  crate").
- **MIT OR Apache-2.0**, the Rust convention, for the whole repo:
  `LICENSE-MIT` and `LICENSE-APACHE` at the root and in each published crate.

**Done 2026-10-05: `llm-rotation/`**, built and passing `cargo publish
--dry-run`, **not yet published.** It holds the client, the presets and the
rotation, with its own `Message` type and no dependency on the mesh;
`coordinator/src/cloud.rs` keeps only the settings that choose providers and
keys. **Publishing is permanent** (a version can be yanked, never deleted), so
it waits for Jon's go-ahead and a crates.io token.

## CI (Proposed 2026-07-12)

Flagged as wanted "when ready" — no scope decided yet (what runs: clippy +
test suite already enforced locally by the pre-commit hook; GitHub Actions
vs. something else; whether it gates pushes to `main` given this is a
solo/direct-to-main repo). Revisit and scope properly when actually picked
up rather than guessing here.

## Puck as Last-Resort Announcement Target (Proposed 2026-07-13)

Triggered by a live incident: `play_announcement` fired three times for a
reminder ("time for Sigmond and the Sea Monsters") and nothing played
anywhere. Root cause — `broadcast_announcement`
(`coordinator/src/audio.rs:464`) fans out only to `nodes_with_feature(Feature::Audio)`,
which today is just pi2; when pi2's paired Bluetooth amp is down (as it was
— `bluetooth: status update ... connected=false` right in that window) there
is no other target, so the announcement is logged as skipped and dropped.
The puck's own "fall back to my speaker" logic (`capability-voice`) only
covers *its own* spoken-reply routing when a live voice session's room-sink
delivery fails — it is not wired into `play_announcement`'s broadcast path
at all, so a coordinator-initiated alert with no originating voice session
currently has nowhere to fall back to.

**Feasibility confirmed live 2026-07-13** (not just protocol theory): ran
the repo's existing `capability-voice --example entities` diagnostic
against the puck (`<puck>:6053`) and it advertises a real `media_player`
entity, independent of any voice-assistant session:

```
ListEntitiesMediaPlayerResponse { object_id: "media_player", key: 2232357057,
  supported_formats: [
    { format: "flac", sample_rate: 48000, channels: 1, purpose: Announcement },
    { format: "flac", sample_rate: 48000, channels: 2, purpose: Default },
  ]
}
MediaPlayerStateResponse { key: 2232357057, state: Idle, volume: 1.0, muted: false }
```

The `purpose: Announcement` format is the same mechanism Home Assistant's
own Voice PE integration uses for proactive announcements/timers — stock
firmware (currently 25.5.2, update to 26.6.0 available), nothing custom to
flash. Push it with a `MediaPlayerCommandRequest { key: 2232357057,
has_media_url: true, media_url: <url>, has_announcement: true, announcement:
true }` over the same ESPHome native-API connection `capability-voice`
already holds open — no wake-word session required, ducks whatever's
playing. The Rust types (`MediaPlayerCommandRequest`,
`ListEntitiesMediaPlayerResponse`, `MediaPlayerStateResponse`) already exist
in the `esphome_client` crate for free — its `build.rs` code-generates every
message with an `option (id)` in the proto file, not a hand-picked subset,
so no crate fork/patch is needed.

Confirmed the puck's ESPHome native API accepts a second concurrent client
without disturbing the production connection (pi1's own heartbeats to the
coordinator were unaffected during the live test) — worth re-checking under
real concurrent use, but not a blocker.

Open item before building: the negotiated announcement format is mono FLAC
— check whether the puck transcodes an arbitrary media URL server-side or
whether the existing Piper TTS output (WAV, per Phase 1 of
`plans/audio-output-integration.md`) needs converting first.

This is exactly the "room speaker → puck → nothing" fallback chain
`plans/audio-output-integration.md`'s Phase 6 already named as the target
design (see that file for the full room-routing policy) — this entry
narrows it to the specific, now-proven mechanism for reaching the puck
out-of-band. Implementation: extend `broadcast_announcement`/
`handle_audio_announce` (`coordinator/src/audio.rs`) to add the puck as a
final target when every other `Feature::Audio` node fails, using this
`MediaPlayerCommandRequest` path.

## Home Network Throughput Investigation (Proposed 2026-07-15)

The mesh router measures roughly half the throughput of the ISP router that
feeds it. Chase where the loss actually is instead of guessing. Known
facts from a separate domain DNS work (2026-07-15): the mesh router's WAN sits
on `<node-old>` behind the ISP router box at `<isp-router>` — so the LAN is
**double-NATted** — and the mesh router's upstream DNS now points at 1.1.1.1
(changed from `<isp-router>` after the ISP router box served stale records; DNS
is latency-only, irrelevant to throughput).

Test plan, in order:
1. **Wired test through the mesh router** vs the same test wired to the ISP router
   box — separates routing loss from Wi-Fi limits. (Prime suspect: the
   halving was measured over Wi-Fi on a 2×2 Wi-Fi 6 client whose
   real-world ceiling is ~500–700 Mbps regardless of router.)
2. **Check the mesh router WAN link rate** and the cable between the ISP router and the mesh router
   (should negotiate ≥1 Gbps).
3. **Audit the mesh router features** that tax the routing path: QoS, traffic
   meter, Netgear Armor.
4. If double NAT turns out to be implicated, consider **the mesh router AP mode**
   (the ISP router box routes, the mesh router does Wi-Fi only) — but this re-shuffles the
   LAN, and mesh device IPs are baked into configs (pi1 `<pi1>`,
   SLZB-06 `<slzb-06>` per its z2m serial.port fix), so it needs a
   planned migration, not a casual toggle.

Related gotcha (2026-07-16): the laptop turned up with DNS from the ISP router
box (`<isp-router>`) — either it hops between the ISP router's own Wi-Fi and
the mesh router's, or the adapter's static DNS got reset. Devices on the ISP router
side get its (stale-prone) DNS cache. While investigating, set the ISP router
box's DNS forwarders to 1.1.1.1 as well, and check which SSIDs the
laptop auto-joins.

## Phase 12 — Distributed Execution

- Multi-node inference
- Pipeline parallelism
- Tensor parallelism

## Phase 13 — Auto-scaling

- Dynamic node joining
- Cloud integration
