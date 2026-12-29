#!/bin/sh
# Cuts the real recordings into Money Grove's sounds: mono, 44.1 kHz, 16-bit, peaks at -8 dB.
set -e
cd "$(dirname "$0")"
O=out
cut() { # in start dur fadeout out
  ffmpeg -y -loglevel error -ss "$2" -t "$3" -i "$1" -ac 1 -ar 44100 -af "afade=t=in:d=0.005,afade=t=out:st=$(echo "$3 - $4" | bc | sed "s/^\./0./"):d=$4" -c:a pcm_s16le "$5"
}
norm() { # in out
  peak=$(ffmpeg -hide_banner -i "$1" -af volumedetect -f null - 2>&1 | sed -n 's/.*max_volume: \(-*[0-9.]*\) dB/\1/p')
  gain=$(echo "-8 - ($peak)" | bc | sed "s/^\./0./;s/^-\./-0./")
  ffmpeg -y -loglevel error -i "$1" -af "volume=${gain}dB" -c:a pcm_s16le "$2"
}
R1="BIRDSong_Robin 1 (ID 1667)_BigSoundBank.com.wav"
R5="BIRDSong_Robin 5 (ID 1671)_BigSoundBank.com.wav"
cut "$R1" 0.17 1.92 0.25 t_startup.wav
cut "$R5" 0.12 0.31 0.08 t_chirp.wav
cut "WINGBird_Flight bird 1 (ID 2891)_BigSoundBank.com.wav" 0.25 0.32 0.12 t_flutter.wav
cut "WINGBird_Flight of a pigeon (ID 0840)_BigSoundBank.com.wav" 0 1.3 0.3 t_flight.wav
cut "DOORKnck_Door (ID 0015)_BigSoundBank.com.wav" 0.14 0.12 0.04 t_knock.wav
cut "OBJCoin_Coin in cup 1 (ID 0339)_BigSoundBank.com.wav" 0 0.66 0.15 t_moneyin.wav
cut "Cha_Ching_Register-Muska666-173262285.wav" 0 1.5 0.35 t_moneyout.wav
cut "BELLHand_Small bell 1 (ID 0292)_BigSoundBank.com.wav" 0 1.25 0.45 t_bell.wav
cut "BELLHand_Small bell 1 (ID 0292)_BigSoundBank.com.wav" 0 0.45 0.2 t_bellshort.wav
cut "Water Drop-SoundBible.com-2039669379.wav" 0.17 0.45 0.15 t_cleared.wav
cut "MUSCChim_Chimes dream 1 (ID 2079)_BigSoundBank.com.wav" 0 1.6 0.5 t_goal.wav
cut "WOODBrk_Broken twigs 2 (ID 1300)_BigSoundBank.com.wav" 0.16 0.26 0.1 t_pluck.wav
cut "PAPRHndl_Turned page (ID 0164)_BigSoundBank.com.wav" 0 0.43 0.1 t_page.wav
# The bell a little lower, for the second note of "going down", and higher for "going up".
ffmpeg -y -loglevel error -i t_bellshort.wav -af "asetrate=44100*0.84,aresample=44100" t_belllow.wav
ffmpeg -y -loglevel error -i t_bellshort.wav -af "asetrate=44100*1.19,aresample=44100" t_bellhigh.wav
# Settling: a little flutter of wings, then the small chirp.
ffmpeg -y -loglevel error -i t_flutter.wav -i t_chirp.wav -filter_complex "[1]adelay=230|230,volume=0.8[c];[0][c]amix=inputs=2:normalize=0:duration=longest" t_saved.wav
# Saving didn't work: a knock and the bird's call, twice.
ffmpeg -y -loglevel error -i t_knock.wav -i t_chirp.wav -i t_knock.wav -i t_chirp.wav -filter_complex "[1]adelay=150|150[a];[2]adelay=520|520[b];[3]adelay=670|670[c];[0][a][b][c]amix=inputs=4:normalize=0:duration=longest" t_savefailed.wav
# A bill added: a page, then two bells going down. Income: a page, then two bells going up.
ffmpeg -y -loglevel error -i t_page.wav -i t_bellshort.wav -i t_belllow.wav -filter_complex "[1]adelay=250|250[a];[2]adelay=480|480[b];[0][a][b]amix=inputs=3:normalize=0:duration=longest" t_billadded.wav
ffmpeg -y -loglevel error -i t_page.wav -i t_belllow.wav -i t_bellshort.wav -filter_complex "[1]adelay=250|250[a];[2]adelay=480|480[b];[0][a][b]amix=inputs=3:normalize=0:duration=longest" t_incomeadded.wav
norm t_startup.wav $O/startup.wav
norm t_chirp.wav $O/bird-chirp.wav
norm t_saved.wav $O/saved.wav
norm t_savefailed.wav $O/save-failed.wav
norm t_moneyin.wav $O/money-in.wav
norm t_moneyout.wav $O/money-out.wav
norm t_bell.wav $O/bill-due.wav
norm t_cleared.wav $O/cleared.wav
norm t_goal.wav $O/goal-reached.wav
norm t_pluck.wav $O/fruit-pluck.wav
norm t_billadded.wav $O/bill-added.wav
norm t_incomeadded.wav $O/income-added.wav
norm t_flight.wav $O/bird-flight.wav
# A tree grows: one soft rustle of dry leaves, eased in so it isn't a footstep's crunch.
ffmpeg -y -loglevel error -ss 1.12 -t 0.65 -i "FOLYFeet_Feet in leaves 2 (ID 2889)_BigSoundBank.com.wav" -ac 1 -ar 44100 -af "highpass=f=300,afade=t=in:d=0.12,afade=t=out:st=0.4:d=0.25" -c:a pcm_s16le t_rustle.wav
norm t_rustle.wav $O/leaf-rustle.wav
# The chirp is a sustained note, so it sounds louder than its peak says: a little quieter.
ffmpeg -y -loglevel error -i $O/bird-chirp.wav -af "volume=-4dB" -c:a pcm_s16le t_c.wav && mv t_c.wav $O/bird-chirp.wav
# The alternate wing sound: a shorter, quicker flutter.
ffmpeg -y -loglevel error -ss 0.27 -t 0.7 -i "WINGBird_Flight bird 1 (ID 2891)_BigSoundBank.com.wav" -ac 1 -ar 44100 -af "afade=t=in:d=0.005,afade=t=out:st=0.5:d=0.2" -c:a pcm_s16le t_altflight.wav
norm t_altflight.wav $O/alt-bird-flight.wav
