# Valide la boîte « Enregistrer sous » d'un programme, avec le nom et le dossier proposés, par message Windows, sans dépendre de la fenêtre qui a le clavier.
param([int]$Processus)
$ErrorActionPreference = 'Stop'
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices;
public static class Boite {
  delegate bool Vue(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Vue v, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  static string Classe(IntPtr h) { var s = new StringBuilder(99); GetClassName(h, s, 99); return s.ToString(); }
  public static string Valider(uint processus) {
    IntPtr boite = IntPtr.Zero;
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); if (p == processus && IsWindowVisible(h) && Classe(h) == "#32770") boite = h; return true; }, IntPtr.Zero);
    if (boite == IntPtr.Zero) return "boîte absente";
    PostMessage(boite, 0x0111, (IntPtr)1, IntPtr.Zero);
    return "validée";
  }
}
'@
$r = [Boite]::Valider($Processus); $r; if ($r -ne 'validée') { exit 1 }
