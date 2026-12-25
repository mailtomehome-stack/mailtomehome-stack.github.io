# Remplit la boîte « Enregistrer sous » d'un programme par messages Windows, sans dépendre de la fenêtre qui a le clavier.
param([int]$Processus, [string]$Fichier)
$ErrorActionPreference = 'Stop'
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices;
public static class Boite {
  delegate bool Vue(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(Vue v, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr p, Vue v, IntPtr l);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern int GetDlgCtrlID(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessage(IntPtr h, uint m, IntPtr w, string l);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
  static string Classe(IntPtr h) { var s = new StringBuilder(99); GetClassName(h, s, 99); return s.ToString(); }
  public static string Remplir(uint processus, string fichier) {
    IntPtr boite = IntPtr.Zero, nom = IntPtr.Zero;
    EnumWindows((h, l) => { uint p; GetWindowThreadProcessId(h, out p); if (p == processus && IsWindowVisible(h) && Classe(h) == "#32770") boite = h; return true; }, IntPtr.Zero);
    if (boite == IntPtr.Zero) return "boîte absente";
    EnumChildWindows(boite, (h, l) => { if (Classe(h) == "Edit" && GetDlgCtrlID(h) == 1001) nom = h; return true; }, IntPtr.Zero);
    if (nom == IntPtr.Zero) return "champ du nom absent";
    SendMessage(nom, 0x000C, IntPtr.Zero, fichier);
    PostMessage(boite, 0x0111, (IntPtr)1, IntPtr.Zero);
    return "rempli";
  }
}
'@
$r = [Boite]::Remplir($Processus, $Fichier); $r; if ($r -ne 'rempli') { exit 1 }
