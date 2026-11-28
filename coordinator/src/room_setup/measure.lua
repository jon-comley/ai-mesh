-- Measure one recorded "go" for the Set up room process: level, clipping, noise
-- floor, a third-octave spectrum of the played part, and the strongest narrow line.
-- Runs inside REAPER through the ai-mesh daemon. TRACK and BACK are filled in by
-- the coordinator: the track's lower-case name, and which item counting from the
-- newest (0 = the go just recorded). Returns one line of JSON.
local target = 'TRACK'
local back = BACK
local tr = nil
for i = 0, reaper.CountTracks(0) - 1 do
  local t = reaper.GetTrack(0, i)
  local _, nm = reaper.GetSetMediaTrackInfo_String(t, 'P_NAME', '', false)
  if nm:lower() == target then tr = t; break end
end
if not tr then error("no track named '" .. target .. "'") end
local n = reaper.CountTrackMediaItems(tr)
if n - 1 - back < 0 then error('nothing was recorded: is the track armed?') end
local take = reaper.GetActiveTake(reaper.GetTrackMediaItem(tr, n - 1 - back))
if not take then error('the recorded item has no take') end
local src = reaper.GetMediaItemTake_Source(take)
local sr = reaper.GetMediaSourceSampleRate(src)
if sr <= 0 then sr = 48000 end

local N = 16384
local acc = reaper.CreateTakeAudioAccessor(take)
local t0 = reaper.GetAudioAccessorStartTime(acc) + 0.3 -- skip the start click
local t1 = reaper.GetAudioAccessorEndTime(acc)
local buf = reaper.new_array(N)
local hann = {}
for i = 1, N do hann[i] = 0.5 - 0.5 * math.cos(2 * math.pi * (i - 1) / N) end

-- Third-octave bands, 63 Hz to 10 kHz, as bin ranges of the N-point FFT.
local centres = {63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000,
  1250, 1600, 2000, 2500, 3150, 4000, 5000, 6300, 8000, 10000}
local lo, hi = {}, {}
for b, c in ipairs(centres) do
  lo[b] = math.max(1, math.ceil(c / 2 ^ (1 / 6) * N / sr))
  hi[b] = math.min(N / 2 - 1, math.ceil(c * 2 ^ (1 / 6) * N / sr) - 1)
end
local kmin, kmax = math.floor(40 * N / sr), math.floor(8000 * N / sr)

local peak, clipped, frames = 0, 0, {}
local t = t0
while t + N / sr <= t1 do
  buf.clear()
  reaper.GetAudioAccessorSamples(acc, sr, 1, t, N, buf)
  local sum = 0
  for i = 1, N do
    local v = buf[i]
    local a = v < 0 and -v or v
    if a > peak then peak = a end
    if a >= 0.999 then clipped = clipped + 1 end
    sum = sum + v * v
    buf[i] = v * hann[i]
  end
  buf.fft_real(N, true)
  local f = {rms = math.sqrt(sum / N), band = {}, line = {}}
  for b = 1, #centres do
    local p = 0
    for k = lo[b], hi[b] do
      local re, im = buf[2 * k + 1], buf[2 * k + 2]
      p = p + re * re + im * im
    end
    f.band[b] = p
  end
  for k = kmin, kmax do
    local re, im = buf[2 * k + 1], buf[2 * k + 2]
    f.line[k] = re * re + im * im
  end
  frames[#frames + 1] = f
  t = t + N / sr
end
reaper.DestroyAudioAccessor(acc)
if #frames == 0 then error('under half a second was recorded') end

local loudest, floor = 0, math.huge
for _, f in ipairs(frames) do
  if f.rms > loudest then loudest = f.rms end
  if f.rms < floor then floor = f.rms end
end
-- The played part: frames within 30 dB of the loudest.
local band, line, used, sumsq = {}, {}, 0, 0
for b = 1, #centres do band[b] = 0 end
for k = kmin, kmax do line[k] = 0 end
for _, f in ipairs(frames) do
  if f.rms >= loudest * 0.0316 then
    used = used + 1
    sumsq = sumsq + f.rms * f.rms
    for b = 1, #centres do band[b] = band[b] + f.band[b] end
    for k = kmin, kmax do line[k] = line[k] + f.line[k] end
  end
end

local function db(x) return x > 1e-10 and 20 * math.log(x, 10) or -200 end
local function pdb(x) return x > 1e-20 and 10 * math.log(x, 10) or -200 end

-- Band levels in dB relative to the sum of all bands, so they describe the
-- shape of the sound whatever its level.
local total = 0
for b = 1, #centres do total = total + band[b] end
local bands = {}
for b = 1, #centres do bands[b] = string.format('%.1f', pdb(band[b]) - pdb(total)) end

-- The strongest narrow line: a bin that is the top of its neighbourhood and
-- stands well above the average a third of an octave either side.
local ring_hz, ring_db = 0, 0
for k = kmin + 3, kmax - 3 do
  local v = line[k]
  if v > line[k - 1] and v > line[k + 1] and v > line[k - 2] and v > line[k + 2] then
    local a, b2 = math.max(kmin, math.floor(k / 1.26)), math.min(kmax, math.ceil(k * 1.26))
    local s, c = 0, 0
    for j = a, b2 do
      if j < k - 2 or j > k + 2 then s = s + line[j]; c = c + 1 end
    end
    local over = pdb(v) - pdb(s / math.max(c, 1))
    if over > ring_db then ring_db = over; ring_hz = k * sr / N end
  end
end

return string.format(
  '{"secs":%.1f,"peak_db":%.1f,"rms_db":%.1f,"floor_db":%.1f,"clipped":%d,"ring_hz":%.0f,"ring_db":%.1f,"bands_db":[%s]}',
  #frames * N / sr, db(peak), db(math.sqrt(sumsq / math.max(used, 1))), db(floor), clipped,
  ring_hz, ring_db, table.concat(bands, ','))
