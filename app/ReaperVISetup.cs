// ReaperVI Setup: a small Windows front end for setup_reaper.py.
//
// It finds Python, Mass Effect 3 LE, GTA VI and the launcher with VISE in it (any launcher), lets the player pick the
// sizes, then runs setup_reaper.py and shows its progress. Everything the mod needs from Mass Effect 3
// is built on the player's own PC from their own copy; this program and ReaperVI.asi carry none of it.
//
// Built with the C# compiler that ships with the .NET Framework 4.x in every Windows 10/11 install
// (see build_app.cmd), so it needs nothing else installed. C# 5 only: no string interpolation, no `?.`.

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Web.Script.Serialization;
using System.Windows.Forms;

[assembly: System.Reflection.AssemblyTitle("ReaperVI Setup")]
[assembly: System.Reflection.AssemblyProduct("ReaperVI")]
[assembly: System.Reflection.AssemblyVersion("0.14.1.0")]
[assembly: System.Reflection.AssemblyFileVersion("0.14.1.0")]

namespace ReaperVISetup
{
    static class Program
    {
        [STAThread]
        static void Main()
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.Run(new SetupForm());
        }
    }

    sealed class FolderRow
    {
        public TextBox Box;
        public Label Status;
        public Func<string, bool> Valid;
    }

    sealed class SetupForm : Form
    {
        const string Version = "0.14.1";
        const int NeedsUmodel = 3; // setup_reaper.py, EXIT_NEEDS_UMODEL
        const string UmodelPage = "https://www.gildor.org/en/projects/umodel";
        static readonly Color Accent = Color.FromArgb(200, 30, 40);

        readonly string baseDir = AppDomain.CurrentDomain.BaseDirectory;
        string pythonExe;
        string[] pythonPrefix = new string[0];
        bool cargoFound;

        FolderRow me3Row, gtaRow, runnerRow;
        RadioButton canonRadio, customRadio;
        NumericUpDown sovUpDown, harUpDown, desUpDown;
        CheckBox audioCheck;
        Label pythonLabel, stepLabel, customNote;
        LinkLabel pythonLink;
        ProgressBar progress;
        TextBox logBox;
        Button installButton, uninstallButton, closeButton;
        Process running;
        // What setup_reaper.py says the user should know once it is done (its "ATTENTION:" lines)
        readonly List<string> attention = new List<string>();
        float dpi = 1f;

        // Pixel sizes below are at 96 DPI (100 %); this scales them to the screen's DPI.
        int S(int px) { return (int)Math.Round(px * dpi); }

        public SetupForm()
        {
            Text = "ReaperVI Setup " + Version;
            using (var g = CreateGraphics()) dpi = Math.Max(1f, g.DpiX / 96f);
            Font = new Font("Segoe UI", 9f);
            AutoScaleMode = AutoScaleMode.None;
            ClientSize = new Size(S(780), S(720));
            MinimumSize = new Size(S(720), S(640));
            StartPosition = FormStartPosition.CenterScreen;
            try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); } catch { }

            var root = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 1, Padding = new Padding(14) };
            root.RowStyles.Add(new RowStyle(SizeType.AutoSize));
            root.RowStyles.Add(new RowStyle(SizeType.AutoSize));
            root.RowStyles.Add(new RowStyle(SizeType.AutoSize));
            root.RowStyles.Add(new RowStyle(SizeType.AutoSize));
            root.RowStyles.Add(new RowStyle(SizeType.Percent, 100f));
            root.RowStyles.Add(new RowStyle(SizeType.AutoSize));
            Controls.Add(root);

            // Header
            var header = new Label
            {
                Text = "ReaperVI: Sovereign, Harbinger and a Destroyer for GTA VI",
                Font = new Font("Segoe UI Semibold", 13f),
                ForeColor = Accent,
                AutoSize = true,
                Margin = new Padding(0, 0, 0, 2),
            };
            var sub = new Label
            {
                Text = "Builds the Reapers' models, textures, animations and sounds from your own copy of Mass Effect 3 " +
                       "Legendary Edition, then installs them with the plugin into your GTA VI launcher's folder, whichever launcher you use with VISE. " +
                       "No game files are changed. Close GTA VI before installing.",
                AutoSize = true,
                MaximumSize = new Size(S(740), 0),
                Margin = new Padding(0, 0, 0, 10),
            };
            var head = new FlowLayoutPanel { FlowDirection = FlowDirection.TopDown, AutoSize = true, WrapContents = false };
            head.Controls.Add(header);
            head.Controls.Add(sub);
            root.Controls.Add(head);

            // Folders
            var folders = new GroupBox { Text = "Folders", Dock = DockStyle.Fill, AutoSize = true, Padding = new Padding(8) };
            var grid = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 4, AutoSize = true };
            grid.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
            grid.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100f));
            grid.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
            grid.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
            me3Row = AddFolderRow(grid, 0, "Mass Effect 3 (LE)", IsMe3);
            gtaRow = AddFolderRow(grid, 1, "GTA VI", IsGta);
            runnerRow = AddFolderRow(grid, 2, "Launcher with VISE", IsRunner);
            var hint = new Label
            {
                Text = "Mass Effect 3: the ...\\Mass Effect Legendary Edition\\Game\\ME3 folder.   GTA VI: the folder with levels.rpf.   " +
                       "Launcher: the folder VISE is installed in (it has vise_core.dll). Any launcher will do.",
                AutoSize = true,
                ForeColor = SystemColors.GrayText,
                MaximumSize = new Size(S(720), 0),
                Margin = new Padding(3, 4, 3, 0),
            };
            grid.Controls.Add(hint, 0, 3);
            grid.SetColumnSpan(hint, 4);
            folders.Controls.Add(grid);
            root.Controls.Add(folders);

            // Options
            var options = new GroupBox { Text = "Options", Dock = DockStyle.Fill, AutoSize = true, Padding = new Padding(8) };
            var opt = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 1, AutoSize = true };
            canonRadio = new RadioButton { Text = "Canon sizes (recommended): Sovereign and Harbinger 2,000 m, the Destroyer 160 m", AutoSize = true, Checked = true };
            customRadio = new RadioButton { Text = "Custom sizes (rebuilds the plugin: needs Rust and the Visual Studio C++ Build Tools)", AutoSize = true };
            canonRadio.CheckedChanged += delegate { UpdateCustom(); };
            var sizes = new FlowLayoutPanel { AutoSize = true, Margin = new Padding(20, 0, 0, 0) };
            sovUpDown = AddSize(sizes, "Sovereign", 2000);
            harUpDown = AddSize(sizes, "Harbinger", 2000);
            desUpDown = AddSize(sizes, "Destroyer", 160);
            customNote = new Label { AutoSize = true, ForeColor = SystemColors.GrayText, Margin = new Padding(20, 0, 0, 4) };
            audioCheck = new CheckBox { Text = "Include the sounds (Reaper horns, stomps, beams)", AutoSize = true, Checked = true };
            opt.Controls.Add(canonRadio);
            opt.Controls.Add(customRadio);
            opt.Controls.Add(sizes);
            opt.Controls.Add(customNote);
            opt.Controls.Add(audioCheck);
            var py = new FlowLayoutPanel { AutoSize = true, Margin = new Padding(0, 6, 0, 0) };
            pythonLabel = new Label { AutoSize = true, Margin = new Padding(0, 3, 8, 0) };
            pythonLink = new LinkLabel { Text = "Get Python", AutoSize = true, Visible = false, Margin = new Padding(0, 3, 0, 0) };
            pythonLink.LinkClicked += delegate { OpenUrl("https://www.python.org/downloads/windows/"); };
            py.Controls.Add(pythonLabel);
            py.Controls.Add(pythonLink);
            opt.Controls.Add(py);
            options.Controls.Add(opt);
            root.Controls.Add(options);

            // Progress
            var prog = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 1, AutoSize = true, Margin = new Padding(0, 6, 0, 4) };
            stepLabel = new Label { Text = "Ready.", AutoSize = true, UseMnemonic = false };
            progress = new ProgressBar { Dock = DockStyle.Fill, Maximum = 7, Height = S(18) };
            prog.Controls.Add(stepLabel);
            prog.Controls.Add(progress);
            root.Controls.Add(prog);

            logBox = new TextBox
            {
                Multiline = true,
                ReadOnly = true,
                ScrollBars = ScrollBars.Vertical,
                Dock = DockStyle.Fill,
                Font = new Font("Consolas", 8.5f),
                BackColor = Color.FromArgb(24, 24, 28),
                ForeColor = Color.FromArgb(220, 220, 220),
                WordWrap = true,
            };
            root.Controls.Add(logBox);

            // Buttons
            var buttons = new FlowLayoutPanel { FlowDirection = FlowDirection.RightToLeft, Dock = DockStyle.Fill, AutoSize = true, Margin = new Padding(0, 8, 0, 0) };
            closeButton = new Button { Text = "Close", AutoSize = true, Padding = new Padding(10, 2, 10, 2) };
            installButton = new Button { Text = "Install", AutoSize = true, Padding = new Padding(16, 2, 16, 2), BackColor = Accent, ForeColor = Color.White, FlatStyle = FlatStyle.Flat };
            uninstallButton = new Button { Text = "Uninstall", AutoSize = true, Padding = new Padding(10, 2, 10, 2) };
            closeButton.Click += delegate { Close(); };
            installButton.Click += delegate { StartInstall(); };
            uninstallButton.Click += delegate { StartUninstall(); };
            buttons.Controls.Add(closeButton);
            buttons.Controls.Add(installButton);
            buttons.Controls.Add(uninstallButton);
            root.Controls.Add(buttons);
            AcceptButton = installButton;

            FormClosing += OnClosing;
            Shown += delegate { Detect(); };
        }

        // ---- Layout helpers ------------------------------------------------------------------------

        FolderRow AddFolderRow(TableLayoutPanel grid, int row, string label, Func<string, bool> valid)
        {
            var r = new FolderRow { Valid = valid };
            grid.Controls.Add(new Label { Text = label, AutoSize = true, Anchor = AnchorStyles.Left, Margin = new Padding(3, 7, 8, 3) }, 0, row);
            r.Box = new TextBox { Dock = DockStyle.Fill, Margin = new Padding(3, 4, 3, 3) };
            r.Status = new Label { AutoSize = true, Anchor = AnchorStyles.Left, Width = S(70), Margin = new Padding(6, 7, 3, 3) };
            var browse = new Button { Text = "Browse...", AutoSize = true };
            r.Box.TextChanged += delegate { UpdateStatus(r); };
            browse.Click += delegate
            {
                using (var dlg = new FolderBrowserDialog { Description = "Choose the " + label + " folder", ShowNewFolderButton = false })
                {
                    if (Directory.Exists(r.Box.Text)) dlg.SelectedPath = r.Box.Text;
                    if (dlg.ShowDialog(this) == DialogResult.OK) r.Box.Text = Normalize(r, dlg.SelectedPath);
                }
            };
            grid.Controls.Add(r.Box, 1, row);
            grid.Controls.Add(browse, 2, row);
            grid.Controls.Add(r.Status, 3, row);
            UpdateStatus(r);
            return r;
        }

        NumericUpDown AddSize(FlowLayoutPanel panel, string name, int value)
        {
            panel.Controls.Add(new Label { Text = name, AutoSize = true, Margin = new Padding(0, 6, 4, 0) });
            var n = new NumericUpDown { Minimum = 40, Maximum = 2500, Increment = 10, Value = value, Width = S(70), Enabled = false };
            panel.Controls.Add(n);
            panel.Controls.Add(new Label { Text = "m", AutoSize = true, Margin = new Padding(2, 6, 14, 0) });
            return n;
        }

        void UpdateCustom()
        {
            bool custom = customRadio.Checked;
            sovUpDown.Enabled = harUpDown.Enabled = desUpDown.Enabled = custom;
            customNote.Text = custom && !cargoFound
                ? "Rust (cargo) wasn't found on this PC, so custom sizes can't be built. Install it from rustup.rs first."
                : "";
        }

        void UpdateStatus(FolderRow r)
        {
            bool ok = r.Box.Text.Trim().Length > 0 && r.Valid(r.Box.Text.Trim());
            r.Status.Text = ok ? "\u2714 Found" : (r.Box.Text.Trim().Length == 0 ? "Not set" : "\u2716 Not valid");
            r.Status.ForeColor = ok ? Color.ForestGreen : Accent;
        }

        // ---- Folder checks (the same as setup_reaper.py's) -----------------------------------------

        static bool IsMe3(string p)
        {
            return File.Exists(Path.Combine(p, "BioGame", "CookedPCConsole", "BioD_Cat002_080Reapers.pcc"));
        }

        static bool IsGta(string p)
        {
            return File.Exists(Path.Combine(p, "levels.rpf")) && File.Exists(Path.Combine(p, "data", "ttdb", "props", "ttdb_props_1_3.ttpf"));
        }

        // Any launcher: what counts is that VISE is in the folder
        static bool IsRunner(string p)
        {
            return File.Exists(Path.Combine(p, "vise_core.dll"));
        }

        // Windows doesn't let anyone write to a DLL that is loaded, so this tells whether the game is running
        // from that folder, whatever its program is called. Nothing is written.
        static bool InUse(string runner)
        {
            foreach (var dll in new[] { Path.Combine(runner, "vise_core.dll"), Path.Combine(runner, "plugins", "ReaperVI.asi") })
            {
                if (!File.Exists(dll)) continue;
                try
                {
                    using (new FileStream(dll, FileMode.Open, FileAccess.Write, FileShare.ReadWrite | FileShare.Delete)) { }
                }
                catch (IOException e)
                {
                    if ((e.HResult & 0xFFFF) == 32) return true; // ERROR_SHARING_VIOLATION
                }
                catch (UnauthorizedAccessException) { }
            }
            return false;
        }

        static string Normalize(FolderRow r, string picked)
        {
            if (r.Valid(picked)) return picked;
            var tries = new List<string> { Path.Combine(picked, "Game", "ME3"), Path.Combine(picked, "ME3") };
            // The launcher's own folder is often the one above the one with VISE in it
            try { tries.AddRange(Directory.GetDirectories(picked)); } catch { }
            for (var up = Directory.GetParent(picked); up != null && tries.Count < 5000; up = up.Parent) tries.Add(up.FullName);
            foreach (var t in tries)
                if (Directory.Exists(t) && r.Valid(t)) return t;
            return picked;
        }

        // ---- Detection -----------------------------------------------------------------------------

        void Detect()
        {
            if (!File.Exists(Path.Combine(baseDir, "setup_reaper.py")))
            {
                Log("setup_reaper.py isn't beside this program. Run ReaperVI Setup from the folder you extracted the release to.");
                installButton.Enabled = uninstallButton.Enabled = false;
                return;
            }
            FindPython();
            if (pythonExe == null)
            {
                pythonLabel.Text = "Python 3.10 or newer wasn't found. Install it (tick \"Add python.exe to PATH\"), then reopen this window.";
                pythonLabel.ForeColor = Accent;
                pythonLink.Visible = true;
                installButton.Enabled = uninstallButton.Enabled = false;
                return;
            }
            stepLabel.Text = "Looking for your games...";
            var t = new Thread(delegate ()
            {
                string json = RunCapture(pythonExe, Args(pythonPrefix, Quote(Path.Combine(baseDir, "setup_reaper.py")) + " --detect"));
                BeginInvoke((Action)delegate { ApplyDetect(json); });
            });
            t.IsBackground = true;
            t.Start();
        }

        void ApplyDetect(string json)
        {
            stepLabel.Text = "Ready.";
            try
            {
                var line = json.Trim();
                int i = line.LastIndexOf("\n{", StringComparison.Ordinal);
                if (i >= 0) line = line.Substring(i + 1);
                var d = (Dictionary<string, object>)new JavaScriptSerializer().DeserializeObject(line);
                Fill(me3Row, d, "me3");
                Fill(gtaRow, d, "gta6");
                Fill(runnerRow, d, "runner");
                cargoFound = d.ContainsKey("cargo") && (bool)d["cargo"];
                bool prebuilt = d.ContainsKey("prebuilt_asi") && (bool)d["prebuilt_asi"];
                if (!prebuilt) canonRadio.Text = "Default sizes: Sovereign and Harbinger 2,000 m, the Destroyer 160 m (builds the plugin with Rust)";
                Log("Python " + d["python"] + " found. Folders detected where possible; check them above, then press Install.");
                var others = d.ContainsKey("other_runners") ? d["other_runners"] as object[] : null;
                if (others != null && others.Length > 0)
                    Log("VISE is in more than one launcher. The one played with last is chosen; the others are:" + Environment.NewLine + "  " + string.Join(Environment.NewLine + "  ", others));
            }
            catch (Exception e)
            {
                Log("Couldn't detect the folders automatically (" + e.Message + "). Choose them with Browse.");
                if (json.Trim().Length > 0) Log(json.Trim());
            }
            UpdateCustom();
        }

        void Fill(FolderRow r, Dictionary<string, object> d, string key)
        {
            if (!d.ContainsKey(key)) return;
            var e = d[key] as Dictionary<string, object>;
            if (e == null) return;
            var p = e["path"] as string;
            if (!string.IsNullOrEmpty(p) && r.Box.Text.Trim().Length == 0) r.Box.Text = p;
        }

        void FindPython()
        {
            // The py launcher first (it picks the newest Python), then python on PATH
            var tries = new List<KeyValuePair<string, string[]>>
            {
                new KeyValuePair<string, string[]>("py", new[] { "-3" }),
                new KeyValuePair<string, string[]>("python", new string[0]),
            };
            foreach (var t in tries)
            {
                string v = RunCapture(t.Key, Args(t.Value, "-c \"import sys; print('%d.%d' % sys.version_info[:2])\"")).Trim();
                var m = Regex.Match(v, @"^(\d+)\.(\d+)$", RegexOptions.Multiline);
                if (!m.Success) continue;
                int major = int.Parse(m.Groups[1].Value), minor = int.Parse(m.Groups[2].Value);
                if (major > 3 || (major == 3 && minor >= 10))
                {
                    pythonExe = t.Key;
                    pythonPrefix = t.Value;
                    pythonLabel.Text = "Python " + m.Value + " will run the setup.";
                    pythonLabel.ForeColor = Color.ForestGreen;
                    return;
                }
            }
        }

        // ---- Running the setup ---------------------------------------------------------------------

        void StartInstall()
        {
            foreach (var r in new[] { me3Row, gtaRow, runnerRow })
            {
                if (!r.Valid(r.Box.Text.Trim()))
                {
                    MessageBox.Show(this, "One of the folders isn't set or isn't valid. Use Browse to choose it.", "ReaperVI Setup", MessageBoxButtons.OK, MessageBoxIcon.Warning);
                    r.Box.Focus();
                    return;
                }
            }
            if (customRadio.Checked && !cargoFound)
            {
                MessageBox.Show(this, "Custom sizes need Rust to rebuild the plugin, and Rust wasn't found. Install it from rustup.rs or use the canon sizes.", "ReaperVI Setup", MessageBoxButtons.OK, MessageBoxIcon.Warning);
                return;
            }
            if (!GameClosed()) return;

            var sb = new StringBuilder();
            sb.Append(Quote(Path.Combine(baseDir, "setup_reaper.py")));
            sb.Append(" --non-interactive");
            sb.Append(" --me3-dir ").Append(Quote(me3Row.Box.Text.Trim()));
            sb.Append(" --gta6-dir ").Append(Quote(gtaRow.Box.Text.Trim()));
            sb.Append(" --runner-dir ").Append(Quote(runnerRow.Box.Text.Trim()));
            if (customRadio.Checked)
            {
                sb.Append(" --height ").Append(sovUpDown.Value);
                sb.Append(" --harbinger-height ").Append(harUpDown.Value);
                sb.Append(" --destroyer-height ").Append(desUpDown.Value);
            }
            if (!audioCheck.Checked) sb.Append(" --skip-audio");
            Run(sb.ToString(), "Installing");
        }

        void StartUninstall()
        {
            if (!IsRunner(runnerRow.Box.Text.Trim()))
            {
                MessageBox.Show(this, "Choose the folder of the launcher first (the one with vise_core.dll).", "ReaperVI Setup", MessageBoxButtons.OK, MessageBoxIcon.Warning);
                return;
            }
            if (MessageBox.Show(this, "Remove ReaperVI (the plugin, its settings, models, textures and sounds) from\n" + runnerRow.Box.Text.Trim() + "?\n\nYour game files aren't touched.",
                    "Uninstall ReaperVI", MessageBoxButtons.YesNo, MessageBoxIcon.Question) != DialogResult.Yes)
                return;
            if (!GameClosed()) return;
            Run(Quote(Path.Combine(baseDir, "setup_reaper.py")) + " --uninstall --non-interactive --runner-dir " + Quote(runnerRow.Box.Text.Trim()), "Uninstalling");
        }

        bool GameClosed()
        {
            if (!InUse(runnerRow.Box.Text.Trim())) return true;
            MessageBox.Show(this, "GTA VI is running. Close it first: its files are locked while it runs.", "ReaperVI Setup", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            return false;
        }

        void Run(string scriptArgs, string what)
        {
            SetBusy(true);
            logBox.Clear();
            progress.Value = 0;
            stepLabel.Text = what + "...";
            var psi = new ProcessStartInfo(pythonExe, Args(pythonPrefix, "-u " + scriptArgs))
            {
                UseShellExecute = false,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                CreateNoWindow = true,
                WorkingDirectory = baseDir,
                StandardOutputEncoding = Encoding.UTF8,
                StandardErrorEncoding = Encoding.UTF8,
            };
            psi.EnvironmentVariables["PYTHONIOENCODING"] = "utf-8";
            psi.EnvironmentVariables["PYTHONUNBUFFERED"] = "1";
            var p = new Process { StartInfo = psi, EnableRaisingEvents = true };
            string lastError = null;
            attention.Clear();
            DataReceivedEventHandler onLine = delegate (object s, DataReceivedEventArgs e)
            {
                if (e.Data == null) return;
                string line = e.Data;
                if (line.StartsWith("ERROR:")) lastError = line.Substring(6).Trim();
                BeginInvoke((Action)delegate { OnLine(line); });
            };
            p.OutputDataReceived += onLine;
            p.ErrorDataReceived += onLine;
            p.Exited += delegate
            {
                p.WaitForExit(); // the last lines can still be on their way
                int code = p.ExitCode;
                BeginInvoke((Action)delegate { Finished(code, what, lastError); });
            };
            try
            {
                p.Start();
            }
            catch (Exception e)
            {
                Log("Couldn't start Python: " + e.Message);
                SetBusy(false);
                return;
            }
            running = p;
            p.BeginOutputReadLine();
            p.BeginErrorReadLine();
        }

        void OnLine(string line)
        {
            Log(line);
            if (line.StartsWith("ATTENTION:")) attention.Add(line.Substring(10).Trim());
            var m = Regex.Match(line, @"^\[(\d+)/(\d+)\]\s*(.*)$");
            if (m.Success)
            {
                int step = int.Parse(m.Groups[1].Value), total = int.Parse(m.Groups[2].Value);
                progress.Maximum = total;
                progress.Value = Math.Min(total, Math.Max(0, step - 1));
                stepLabel.Text = "Step " + step + " of " + total + ": " + m.Groups[3].Value;
            }
        }

        void Finished(int code, string what, string lastError)
        {
            running = null;
            SetBusy(false);
            if (code == 0)
            {
                progress.Value = progress.Maximum;
                stepLabel.Text = what == "Uninstalling" ? "Uninstalled." : attention.Count == 0 ? "Installed." : "Installed, but something needs your attention.";
                if (what == "Installing")
                    MessageBox.Show(this, DoneMessage(attention), "ReaperVI Setup", MessageBoxButtons.OK,
                        attention.Count == 0 ? MessageBoxIcon.Information : MessageBoxIcon.Warning);
            }
            else if (code == NeedsUmodel)
            {
                stepLabel.Text = "UE Viewer is needed first.";
                if (MessageBox.Show(this, "One tool has to be downloaded by hand, once: UE Viewer, which reads Mass Effect 3's files. Its author asks people to get it from the author's own page.\n\n" +
                        "1. Press OK to open that page.\n2. Under Downloads, get the \"Win32 version\" (umodel_win32.zip) and leave it in your Downloads folder.\n3. Come back here and press Install again.",
                        "ReaperVI Setup", MessageBoxButtons.OKCancel, MessageBoxIcon.Information) == DialogResult.OK)
                    OpenUrl(UmodelPage);
            }
            else
            {
                stepLabel.Text = what + " failed (exit code " + code + ").";
                MessageBox.Show(this, (lastError ?? "The setup stopped with an error.") + "\n\nThe log in this window has the details.",
                    "ReaperVI Setup", MessageBoxButtons.OK, MessageBoxIcon.Error);
            }
        }

        static string DoneMessage(List<string> attention)
        {
            const string how = "Start GTA VI with VISE, then press F8 for Sovereign, F3 for Harbinger or F1 for the Destroyer. Or pause the game and open VISE Plugins > ReaperVI.";
            if (attention.Count == 0) return "ReaperVI is installed.\n\n" + how;
            return "ReaperVI is installed, but this needs your attention first:\n\n" + string.Join("\n\n", attention) + "\n\n" + how;
        }

        void SetBusy(bool busy)
        {
            installButton.Enabled = uninstallButton.Enabled = !busy;
            UseWaitCursor = busy;
            closeButton.Text = busy ? "Stop" : "Close";
        }

        void OnClosing(object sender, FormClosingEventArgs e)
        {
            if (running == null) return;
            if (MessageBox.Show(this, "The setup is still running. Stop it?", "ReaperVI Setup", MessageBoxButtons.YesNo, MessageBoxIcon.Warning) != DialogResult.Yes)
            {
                e.Cancel = true;
                return;
            }
            try { running.Kill(); } catch { }
        }

        // ---- Small helpers -------------------------------------------------------------------------

        void Log(string line)
        {
            logBox.AppendText(line + Environment.NewLine);
        }

        static string Quote(string s)
        {
            s = s.TrimEnd('\\');
            if (s.EndsWith(":")) s += "\\\\"; // a whole drive (doubled, or the backslash would escape the quote)
            return "\"" + s + "\"";
        }

        static string Args(string[] prefix, string rest)
        {
            return prefix.Length == 0 ? rest : string.Join(" ", prefix) + " " + rest;
        }

        static string RunCapture(string exe, string args)
        {
            try
            {
                var psi = new ProcessStartInfo(exe, args)
                {
                    UseShellExecute = false,
                    RedirectStandardOutput = true,
                    RedirectStandardError = true,
                    CreateNoWindow = true,
                    StandardOutputEncoding = Encoding.UTF8,
                };
                psi.EnvironmentVariables["PYTHONIOENCODING"] = "utf-8";
                using (var p = Process.Start(psi))
                {
                    string o = p.StandardOutput.ReadToEnd();
                    p.WaitForExit(60000);
                    return o;
                }
            }
            catch
            {
                return "";
            }
        }

        static void OpenUrl(string url)
        {
            try { Process.Start(new ProcessStartInfo(url) { UseShellExecute = true }); } catch { }
        }
    }
}
