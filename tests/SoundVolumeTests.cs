using System; using System.IO; using System.Linq; using MoneyGrove;
static class SoundVolumeTests {
  static int fails = 0;
  static void Check(bool ok, string what){ Console.WriteLine((ok?"PASS ":"FAIL ")+what); if(!ok) fails++; }
  static byte[] Wav(short[] samples){
    var ms = new MemoryStream(); var w = new BinaryWriter(ms);
    w.Write(System.Text.Encoding.ASCII.GetBytes("RIFF")); w.Write(36 + samples.Length*2); w.Write(System.Text.Encoding.ASCII.GetBytes("WAVEfmt "));
    w.Write(16); w.Write((short)1); w.Write((short)1); w.Write(44100); w.Write(88200); w.Write((short)2); w.Write((short)16);
    w.Write(System.Text.Encoding.ASCII.GetBytes("data")); w.Write(samples.Length*2); foreach (var s in samples) w.Write(s);
    return ms.ToArray();
  }
  public static int Run(){
    var wav = Wav(new short[]{ 1000, -2000, 30000 });
    var louder = Sounds.WithVolume(wav, 200);
    Check(BitConverter.ToInt16(louder, 44) == 2000 && BitConverter.ToInt16(louder, 46) == -4000, "200 percent doubles the sound");
    Check(BitConverter.ToInt16(louder, 48) == short.MaxValue, "too loud is capped, not wrapped round into noise");
    Check(BitConverter.ToInt16(Sounds.WithVolume(wav, 50), 44) == 500, "50 percent halves it");
    Check(Sounds.WithVolume(wav, 100) == wav && BitConverter.ToInt16(wav, 44) == 1000, "100 percent leaves it, and the original isn't changed");
    var app = new AppSettings(); app.FixUp();
    Check(app.VolumeOf("money-in") == 100, "a sound plays at 100 percent unless changed");
    app.SetVolume("money-in", 150); app.SetVolume("cleared", 50); app.SetVolume("cleared", 75);
    Check(app.VolumeOf("money-in") == 150 && app.VolumeOf("cleared") == 75 && app.SoundVolumes.Count == 2, "each sound keeps its own volume");
    app.SetVolume("money-in", 100);
    Check(app.VolumeOf("money-in") == 100 && app.SoundVolumes.Count == 1, "back to 100 percent forgets it");
    var round = Storage.Deserialize<AppSettings>(Storage.Serialize(app)); round.FixUp();
    Check(round.VolumeOf("cleared") == 75, "volumes are saved");
    Check(S.VolumeChoice(100) == "100 percent (as made)" && S.SoundVolumeName("Money in") == "Money in volume", "spoken names for the volume boxes");
    return fails;
  }
}
