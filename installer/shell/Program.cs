using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Effects;
using System.Windows.Shapes;
using Microsoft.Win32;

namespace Xiyu.Installer
{
    /// <summary>
    /// A quiet, single-window setup experience. The installer engine stays in
    /// the embedded, tested NSIS component; this shell owns presentation,
    /// path selection and the hand-off to the installed application.
    /// </summary>
    internal static class Program
    {
        [STAThread]
        private static int Main(string[] args)
        {
            try
            {
                string mode = args.Length > 0 ? args[0] : "";
                bool still = false;
                foreach (string arg in args)
                    if (arg == "--still") still = true;
                SetupResources.Prepare();
                var app = new Application();
                app.ShutdownMode = ShutdownMode.OnMainWindowClose;
                var window = new SetupWindow(mode, still);
                app.Run(window);
                return 0;
            }
            catch (Exception error)
            {
                // A failed launch must still explain itself without a raw CLR dialog.
                File.WriteAllText(System.IO.Path.Combine(System.IO.Path.GetTempPath(), "xiyu-installer-preview-error.log"), error.ToString());
                MessageBox.Show("安装程序未能启动。\n\n" + error.Message, "汐屿",
                    MessageBoxButton.OK, MessageBoxImage.Error);
                return 1;
            }
            finally
            {
                SetupResources.Cleanup();
            }
        }
    }

    internal static class Palette
    {
        public static readonly SolidColorBrush Cobalt = Solid("#1B43DB");
        public static readonly SolidColorBrush CobaltBright = Solid("#2C56F6");
        public static readonly SolidColorBrush CobaltDeep = Solid("#1234BE");
        public static readonly SolidColorBrush Ink = Solid("#102152");
        public static readonly SolidColorBrush Cocoa = Solid("#3A251E");
        public static readonly SolidColorBrush CocoaSoft = Solid("#735748");
        public static readonly SolidColorBrush Cream = Solid("#FFF8E9");
        public static readonly SolidColorBrush Butter = Solid("#FFE188");
        public static readonly SolidColorBrush Coral = Solid("#F56B52");
        public static readonly SolidColorBrush Clay = Solid("#A84331");
        public static readonly SolidColorBrush Slate = Solid("#53627F");
        public static readonly SolidColorBrush Muted = Solid("#5D647E");
        public static readonly SolidColorBrush Field = Solid("#FFFCF5");
        public static readonly SolidColorBrush Line = Solid("#DAD2C1");
        public static readonly SolidColorBrush Mist = Solid("#E7ECFF");
        public static readonly SolidColorBrush WhiteWarm = Solid("#FFFCF4");

        public static SolidColorBrush Solid(string value)
        {
            var color = (Color)ColorConverter.ConvertFromString(value);
            var brush = new SolidColorBrush(color);
            brush.Freeze();
            return brush;
        }
    }

    internal static class SetupResources
    {
        public static string WorkDirectory;
        public static string FontFile;
        public static string BackendFile;
        private static bool prepared;

        public static void Prepare()
        {
            if (prepared) return;
            WorkDirectory = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "Xiyu-Setup-" + Process.GetCurrentProcess().Id);
            Directory.CreateDirectory(WorkDirectory);
            FontFile = System.IO.Path.Combine(WorkDirectory, "xiyu-display.ttf");
            BackendFile = System.IO.Path.Combine(WorkDirectory, "installer-engine.exe");
            Extract("Xiyu.Display.ttf", FontFile);
            Extract("Xiyu.Engine.exe", BackendFile);
            prepared = true;
        }

        private static void Extract(string resourceName, string destination)
        {
            using (Stream input = Assembly.GetExecutingAssembly().GetManifestResourceStream(resourceName))
            {
                if (input == null) throw new InvalidOperationException("安装资源不完整：" + resourceName);
                using (var output = new FileStream(destination, FileMode.Create, FileAccess.Write, FileShare.Read))
                    input.CopyTo(output);
            }
        }

        public static void Cleanup()
        {
            if (!prepared || string.IsNullOrEmpty(WorkDirectory)) return;
            try
            {
                if (Directory.Exists(WorkDirectory)) Directory.Delete(WorkDirectory, true);
            }
            catch
            {
                // A trailing font/engine handle can outlive shutdown by a moment.
                // The temp folder is tiny and unique to this process.
            }
        }
    }

    internal sealed class SetupWindow : Window
    {
        private static readonly string VersionLabel = ResolveVersionLabel();
        private const string UninstallKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\Xiyu";
        private const string RunKey = @"Software\Microsoft\Windows\CurrentVersion\Run";
        private const string StartLabel = "开始安装";

        private static string ResolveVersionLabel()
        {
            var attribute = (AssemblyInformationalVersionAttribute)Attribute.GetCustomAttribute(
                typeof(SetupWindow).Assembly, typeof(AssemblyInformationalVersionAttribute));
            return attribute == null ? "development" : attribute.InformationalVersion;
        }

        private readonly FontFamily display;
        private readonly FontFamily text;
        private readonly bool animations;
        private Grid startView;
        private Grid progressView;
        private Grid finishView;
        private Grid errorView;
        private Grid activeView;
        private TextBox pathBox;
        private TextBlock errorLine;
        private Border pathField;
        private CheckBox desktopBox;
        private CheckBox autoStartBox;
        private Button primaryButton;
        private Button secondaryButton;
        private Button browseButton;
        private Button closeButton;
        private TextBlock errorMessage;
        private Border progressTrack;
        private Border progressMover;
        private TranslateTransform progressShift;
        private TextBlock finishEyebrow;
        private TextBlock finishSubtitle;
        private TextBlock openLabel;
        private bool busy;
        private bool installed;
        private string installedAt;
        private string requestedPath;
        private Process engine;
        private readonly string debugMode;

        public SetupWindow(string mode, bool still)
        {
            debugMode = mode ?? "";
            animations = SystemParameters.ClientAreaAnimation && !still && Environment.GetEnvironmentVariable("XIYU_REDUCED_MOTION") != "1";
            display = new FontFamily(new Uri(new Uri(SetupResources.FontFile).AbsoluteUri.Replace("xiyu-display.ttf", "")), "./#Smiley Sans Oblique");
            text = new FontFamily("Microsoft YaHei UI, Noto Sans SC, Segoe UI");
            Title = "汐屿 · 安装";
            Width = 912;
            Height = 640;
            WindowStyle = WindowStyle.None;
            ResizeMode = ResizeMode.NoResize;
            AllowsTransparency = true;
            Background = Brushes.Transparent;
            ShowInTaskbar = true;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            UseLayoutRounding = true;
            SnapsToDevicePixels = true;
            TextOptions.SetTextFormattingMode(this, TextFormattingMode.Display);
            TextOptions.SetTextRenderingMode(this, TextRenderingMode.Grayscale);
            Content = BuildWindow();
            Loaded += OnLoaded;
            PreviewKeyDown += OnWindowKeyDown;
            Closing += OnWindowClosing;
            Closed += OnWindowClosed;
        }

        private UIElement BuildWindow()
        {
            var canvas = new Grid();
            var shell = new Border
            {
                Margin = new Thickness(24),
                CornerRadius = new CornerRadius(30),
                Background = Palette.Cream,
                Effect = new DropShadowEffect
                {
                    Color = Palette.Solid("#07133D").Color,
                    BlurRadius = 34,
                    ShadowDepth = 9,
                    Direction = 270,
                    Opacity = 0.34
                }
            };
            shell.MouseLeftButtonDown += delegate
            {
                if (Mouse.LeftButton == MouseButtonState.Pressed)
                {
                    try { DragMove(); } catch (InvalidOperationException) { }
                }
            };
            var layout = new Grid();
            layout.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(384) });
            layout.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            layout.Children.Add(BuildPoster());

            var right = new Grid();
            right.SetValue(Grid.ColumnProperty, 1);
            startView = BuildStartView();
            progressView = BuildProgressView();
            finishView = BuildFinishView();
            errorView = BuildErrorView();
            right.Children.Add(startView);
            right.Children.Add(progressView);
            right.Children.Add(finishView);
            right.Children.Add(errorView);

            closeButton = new Button
            {
                Width = 34,
                Height = 34,
                HorizontalAlignment = HorizontalAlignment.Right,
                VerticalAlignment = VerticalAlignment.Top,
                Margin = new Thickness(0, 31, 30, 0),
                Style = MakeCircleButtonStyle(),
                ToolTip = "关闭",
                Content = VectorIcon("M6 6 L18 18 M18 6 L6 18", Palette.Ink, 15, 2.1)
            };
            System.Windows.Automation.AutomationProperties.SetName(closeButton, "关闭窗口");
            closeButton.Click += delegate { Close(); };
            right.Children.Add(closeButton);
            layout.Children.Add(right);
            shell.Child = layout;
            canvas.Children.Add(shell);
            return canvas;
        }

        private UIElement BuildPoster()
        {
            const double W = 352;
            const double H = 560;
            var poster = new Grid
            {
                Width = W,
                Height = H,
                Margin = new Thickness(16, 16, 0, 16),
                HorizontalAlignment = HorizontalAlignment.Left,
                VerticalAlignment = VerticalAlignment.Top
            };
            var fondo = new LinearGradientBrush
            {
                StartPoint = new Point(0.05, 0),
                EndPoint = new Point(0.96, 1)
            };
            fondo.GradientStops.Add(new GradientStop(Palette.Solid("#214BE9").Color, 0));
            fondo.GradientStops.Add(new GradientStop(Palette.Solid("#173FD8").Color, 0.48));
            fondo.GradientStops.Add(new GradientStop(Palette.Solid("#1131BC").Color, 1));
            var backdrop = new Border
            {
                Width = W,
                Height = H,
                CornerRadius = new CornerRadius(28),
                Background = fondo,
                Effect = new DropShadowEffect
                {
                    Color = Palette.Solid("#071B72").Color,
                    BlurRadius = 26, ShadowDepth = 8, Direction = 270, Opacity = 0.2
                }
            };
            poster.Children.Add(backdrop);
            var art = new Canvas { Width = W, Height = H, ClipToBounds = true };
            art.Clip = new RectangleGeometry(new Rect(0, 0, W, H), 28, 28);
            poster.Children.Add(art);

            // Orbit + sun: a warm, editorial counterweight to the blue field.
            var orbit = new Ellipse
            {
                Width = 360, Height = 360, Stroke = WithAlpha("#FFE188", 0x66), StrokeThickness = 1.25,
                StrokeDashArray = new DoubleCollection(new double[] { 1.3, 5.1 }),
                RenderTransformOrigin = new Point(0.5, 0.5)
            };
            Canvas.SetLeft(orbit, 48);
            Canvas.SetTop(orbit, 5);
            art.Children.Add(orbit);
            if (animations)
            {
                var spin = new RotateTransform();
                orbit.RenderTransform = spin;
                var turn = new DoubleAnimation(0, 360, TimeSpan.FromSeconds(42))
                {
                    RepeatBehavior = RepeatBehavior.Forever
                };
                spin.BeginAnimation(RotateTransform.AngleProperty, turn);
            }
            var sun = new Ellipse { Width = 260, Height = 260, RenderTransformOrigin = new Point(0.5, 0.5) };
            var sunshine = new RadialGradientBrush
            {
                GradientOrigin = new Point(0.32, 0.26),
                Center = new Point(0.52, 0.52), RadiusX = 0.72, RadiusY = 0.72
            };
            sunshine.GradientStops.Add(new GradientStop(Palette.Solid("#FFFFF0B8").Color, 0));
            sunshine.GradientStops.Add(new GradientStop(Palette.Solid("#FFFFE388").Color, 0.48));
            sunshine.GradientStops.Add(new GradientStop(Palette.Solid("#FFF9CC63").Color, 1));
            sun.Fill = sunshine;
            sun.Effect = new DropShadowEffect
            {
                Color = Palette.Solid("#071B7C").Color, BlurRadius = 34, ShadowDepth = 11, Direction = 270, Opacity = 0.24
            };
            Canvas.SetLeft(sun, 95);
            Canvas.SetTop(sun, 55);
            art.Children.Add(sun);
            if (animations)
            {
                var breathe = new ScaleTransform(1, 1);
                sun.RenderTransform = breathe;
                var swell = new DoubleAnimation(1, 1.022, TimeSpan.FromSeconds(4.8))
                {
                    AutoReverse = true, RepeatBehavior = RepeatBehavior.Forever,
                    EasingFunction = new SineEase { EasingMode = EasingMode.EaseInOut }
                };
                breathe.BeginAnimation(ScaleTransform.ScaleXProperty, swell);
                breathe.BeginAnimation(ScaleTransform.ScaleYProperty, swell);
            }
            var fineOrbit = new Ellipse { Width = 310, Height = 310, Stroke = WithAlpha("#FFF8E9", 0x36), StrokeThickness = 1 };
            Canvas.SetLeft(fineOrbit, 73);
            Canvas.SetTop(fineOrbit, 31);
            art.Children.Add(fineOrbit);

            AddStar(art, 285, 105, 14, Palette.Butter, 0.35);
            AddStar(art, 83, 223, 9, Palette.WhiteWarm, 0.76);
            var planet = new Ellipse { Width = 9, Height = 9, Fill = Palette.Coral };
            Canvas.SetLeft(planet, 106);
            Canvas.SetTop(planet, 87);
            art.Children.Add(planet);

            // A miniature of the actual quiet beige island, drawn as vectors.
            var island = new Border
            {
                Width = 300, Height = 132,
                CornerRadius = new CornerRadius(34),
                Background = new LinearGradientBrush(Palette.Solid("#FFFEF7").Color, Palette.Solid("#FFF9EC").Color, 90),
                BorderBrush = WithAlpha("#FFFFFF", 0xC0), BorderThickness = new Thickness(1),
                Effect = new DropShadowEffect
                {
                    Color = Palette.Solid("#132C9C").Color, BlurRadius = 30, ShadowDepth = 11, Direction = 270, Opacity = 0.3
                }
            };
            var islandGrid = new Grid();
            islandGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(81) });
            islandGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            var ringHost = new Grid { Width = 78, Height = 78, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 0, 0) };
            ringHost.Children.Add(new Ellipse { Width = 76, Height = 76, Stroke = Palette.Solid("#EDF0F6"), StrokeThickness = 6.2 });
            ringHost.Children.Add(new Ellipse { Width = 76, Height = 76, Stroke = Palette.Solid("#B84231"), StrokeThickness = 6.2 });
            var timer = VectorIcon("M12 6.2 A5.8 5.8 0 1 1 11.99 6.2 M12 8.7 V12.3 L14.8 14", Palette.Solid("#4B2B20"), 29, 2.0);
            timer.HorizontalAlignment = HorizontalAlignment.Center;
            timer.VerticalAlignment = VerticalAlignment.Center;
            ringHost.Children.Add(timer);
            islandGrid.Children.Add(ringHost);
            var copy = new StackPanel { VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(10, 0, 0, 0) };
            copy.Children.Add(TextBlock("专注时间", 10.5, Palette.CocoaSoft, FontWeights.Medium, 0));
            var digits = TextBlock("25:00", 37, Palette.Cocoa, FontWeights.Bold, 0);
            digits.Margin = new Thickness(-1, -1, 0, -1);
            digits.FontFamily = text;
            copy.Children.Add(digits);
            copy.Children.Add(TextBlock("一次，只做一件事。", 11, Palette.CocoaSoft, FontWeights.Normal, 0));
            Grid.SetColumn(copy, 1);
            islandGrid.Children.Add(copy);
            island.Child = islandGrid;
            island.Padding = new Thickness(16, 12, 12, 12);
            var islandShift = new TranslateTransform(0, 0);
            island.RenderTransform = islandShift;
            Canvas.SetLeft(island, 25);
            Canvas.SetTop(island, 192);
            art.Children.Add(island);
            if (animations)
            {
                var drift = new DoubleAnimation(0, -5.5, TimeSpan.FromSeconds(2.8))
                {
                    AutoReverse = true, RepeatBehavior = RepeatBehavior.Forever,
                    EasingFunction = new SineEase { EasingMode = EasingMode.EaseInOut }
                };
                islandShift.BeginAnimation(TranslateTransform.YProperty, drift);
            }

            // Wordmark sits over the art like a magazine masthead.
            var wordmark = TextBlock("汐屿.", 38, Palette.Butter, FontWeights.Normal, 0);
            wordmark.FontFamily = display;
            wordmark.Margin = new Thickness(27, 23, 0, 0);
            Canvas.SetLeft(wordmark, 0);
            Canvas.SetTop(wordmark, 0);
            art.Children.Add(wordmark);
            var winTag = TextBlock("WINDOWS", 9.5, WithAlpha("#FFF8E9", 0xD9), FontWeights.Bold, 0);
            winTag.Margin = new Thickness(0, 39, 0, 0);
            Canvas.SetLeft(winTag, 251);
            art.Children.Add(winTag);

            var first = TextBlock("给屏幕，", 50, Palette.Cream, FontWeights.Normal, 0);
            first.FontFamily = display;
            first.Margin = new Thickness(27, 334, 0, 0);
            Canvas.SetLeft(first, 0);
            Canvas.SetTop(first, 0);
            art.Children.Add(first);
            var second = TextBlock("留一点空白。", 50, Palette.Butter, FontWeights.Normal, 0);
            second.FontFamily = display;
            second.Margin = new Thickness(27, 383, 0, 0);
            Canvas.SetLeft(second, 0);
            Canvas.SetTop(second, 0);
            art.Children.Add(second);
            var descriptors = TextBlock("专注  ·  音乐  ·  天气  ·  待确认", 12.2, WithAlpha("#E7EDFF", 0xF2), FontWeights.Medium, 0);
            descriptors.Margin = new Thickness(29, 468, 0, 0);
            Canvas.SetLeft(descriptors, 0);
            art.Children.Add(descriptors);
            var quietDot = new Ellipse { Width = 6, Height = 6, Fill = Palette.Coral };
            Canvas.SetLeft(quietDot, 30);
            Canvas.SetTop(quietDot, 520);
            art.Children.Add(quietDot);
            var quietLine = TextBlock("安静，是一种功能。", 11.5, WithAlpha("#DCE6FF", 0xEA), FontWeights.Normal, 0);
            quietLine.Margin = new Thickness(43, 511, 0, 0);
            Canvas.SetLeft(quietLine, 0);
            art.Children.Add(quietLine);
            return poster;
        }

        private void AddStar(Canvas art, double x, double y, double size, Brush fill, double delay)
        {
            var path = new System.Windows.Shapes.Path
            {
                Data = Geometry.Parse("M12 0 L15.1 8.9 L24 12 L15.1 15.1 L12 24 L8.9 15.1 L0 12 L8.9 8.9 Z"),
                Fill = fill, Width = size, Height = size,
                Stretch = Stretch.Uniform, RenderTransformOrigin = new Point(0.5, 0.5)
            };
            Canvas.SetLeft(path, x);
            Canvas.SetTop(path, y);
            art.Children.Add(path);
            if (!animations) return;
            var twinkle = new DoubleAnimation(0.45, 1, TimeSpan.FromSeconds(2.5 + delay))
            {
                BeginTime = TimeSpan.FromSeconds(delay), AutoReverse = true, RepeatBehavior = RepeatBehavior.Forever,
                EasingFunction = new SineEase { EasingMode = EasingMode.EaseInOut }
            };
            path.BeginAnimation(OpacityProperty, twinkle);
        }

        private Grid BuildStartView()
        {
            var view = MakeView();
            var content = new StackPanel();
            var eyebrow = new StackPanel { Orientation = Orientation.Horizontal, Height = 34 };
            eyebrow.Children.Add(Dot(Palette.Coral, 8));
            eyebrow.Children.Add(TextBlock("安装汐屿", 12.5, Palette.Ink, FontWeights.Bold, 0, new Thickness(9, 0, 0, 0)));
            var version = TextBlock("v" + VersionLabel, 11.5, Palette.Cobalt, FontWeights.Medium, 0, new Thickness(12, 1, 0, 0));
            eyebrow.Children.Add(version);
            content.Children.Add(eyebrow);

            var title = StackPanel(TextBlock("把汐屿，", 63, Palette.Ink, FontWeights.Normal, 0), display,
                TextBlock("安放好。", 63, Palette.Ink, FontWeights.Normal, 0), display);
            title.Margin = new Thickness(-1, 18, 0, 0);
            content.Children.Add(title);

            var subtitle = TextBlock("选好位置，几秒就好。", 15.5, Palette.Slate, FontWeights.Normal, 9);
            subtitle.Margin = new Thickness(1, 9, 0, 0);
            content.Children.Add(subtitle);

            var fieldLabel = TextBlock("安装到", 12.5, Palette.Ink, FontWeights.Bold, 0);
            fieldLabel.Margin = new Thickness(1, 24, 0, 8);
            content.Children.Add(fieldLabel);
            pathField = new Border
            {
                Height = 55, CornerRadius = new CornerRadius(17), Background = Palette.Field,
                BorderBrush = Palette.Line, BorderThickness = new Thickness(1.2)
            };
            var fieldGrid = new Grid();
            fieldGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(42) });
            fieldGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            fieldGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(88) });
            var folder = VectorIcon("M3 7.5 A2 2 0 0 1 5 5.5 H9.2 L11.2 8.1 H19 A2 2 0 0 1 21 10.1 V18 A2 2 0 0 1 19 20 H5 A2 2 0 0 1 3 18 Z", Palette.Cobalt, 19, 1.8);
            folder.Margin = new Thickness(16, 0, 0, 0);
            folder.HorizontalAlignment = HorizontalAlignment.Left;
            folder.VerticalAlignment = VerticalAlignment.Center;
            fieldGrid.Children.Add(folder);
            pathBox = new TextBox
            {
                BorderThickness = new Thickness(0), Background = Brushes.Transparent,
                Foreground = Palette.Ink, FontFamily = text, FontSize = 14.3, FontWeight = FontWeights.Medium,
                VerticalContentAlignment = VerticalAlignment.Center, Padding = new Thickness(0),
                CaretBrush = Palette.Cobalt, SelectionBrush = Palette.Cobalt, AcceptsReturn = false,
                Text = GetInitialPath()
            };
            System.Windows.Automation.AutomationProperties.SetName(pathBox, "安装位置");
            TextOptions.SetTextFormattingMode(pathBox, TextFormattingMode.Display);
            Grid.SetColumn(pathBox, 1);
            fieldGrid.Children.Add(pathBox);
            browseButton = new Button
            {
                Content = "更改…", Height = 38, Width = 75, Margin = new Thickness(0, 0, 8, 0),
                VerticalAlignment = VerticalAlignment.Center, HorizontalAlignment = HorizontalAlignment.Right,
                Style = MakeQuietButtonStyle(), FontFamily = text, FontSize = 12.5, FontWeight = FontWeights.Bold
            };
            ToolTipService.SetToolTip(browseButton, "选择其他安装文件夹");
            browseButton.Click += BrowseClicked;
            Grid.SetColumn(browseButton, 2);
            fieldGrid.Children.Add(browseButton);
            pathField.Child = fieldGrid;
            content.Children.Add(pathField);

            errorLine = TextBlock("", 12, Palette.Clay, FontWeights.Medium, 0);
            errorLine.MinHeight = 22;
            errorLine.Margin = new Thickness(1, 6, 0, 0);
            errorLine.TextWrapping = TextWrapping.Wrap;
            content.Children.Add(errorLine);

            desktopBox = MakeCheckBox("创建桌面快捷方式");
            autoStartBox = MakeCheckBox("开机时自动启动");
            LoadInstallPreferences();
            var options = new StackPanel { Margin = new Thickness(1, 5, 0, 0) };
            desktopBox.Margin = new Thickness(0, 0, 0, 12);
            options.Children.Add(desktopBox);
            options.Children.Add(autoStartBox);
            content.Children.Add(options);

        primaryButton = new Button { Style = MakePrimaryButtonStyle(), Height = 64, Width = 304, IsDefault = true, Content = PrimaryContent(StartLabel) };
        System.Windows.Automation.AutomationProperties.SetName(primaryButton, StartLabel);
            primaryButton.Click += InstallClicked;
            secondaryButton = new Button { Style = MakeOutlineButtonStyle(), Height = 64, Width = 84, Content = "取消", IsCancel = false };
            secondaryButton.Click += delegate { Close(); };
            var actions = new Grid { Margin = new Thickness(0, 25, 0, 0), Width = 400, HorizontalAlignment = HorizontalAlignment.Left };
            actions.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(304) });
            actions.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            actions.Children.Add(primaryButton);
            Grid.SetColumn(secondaryButton, 1);
            secondaryButton.HorizontalAlignment = HorizontalAlignment.Right;
            actions.Children.Add(secondaryButton);
            content.Children.Add(actions);

            var fine = TextBlock("未签名预览版  ·  Windows 10 / 11 x64  ·  免费开源", 11.3, Palette.Muted, FontWeights.Normal, 0);
            fine.Margin = new Thickness(1, 21, 0, 0);
            content.Children.Add(fine);
            view.Children.Add(content);
            return view;
        }

        private Grid BuildProgressView()
        {
            var view = MakeView();
            var content = new StackPanel();
            content.Children.Add(Eyebrow("正在安装", Palette.Coral));
            var title = StackPanel(TextBlock("稍等一下，", 63, Palette.Ink, FontWeights.Normal, 0), display,
                TextBlock("马上就好。", 63, Palette.Ink, FontWeights.Normal, 0), display);
            title.Margin = new Thickness(-1, 18, 0, 0);
            content.Children.Add(title);
            var subtitle = TextBlock("正在把汐屿安放到屏幕顶端。", 15.5, Palette.Slate, FontWeights.Normal, 9);
            subtitle.Margin = new Thickness(1, 9, 0, 0);
            content.Children.Add(subtitle);
            var accent = new Border
            {
                Width = 64, Height = 6, CornerRadius = new CornerRadius(3), Background = Palette.Butter,
                HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(1, 54, 0, 0)
            };
            content.Children.Add(accent);
            progressTrack = new Border
            {
                Width = 400, Height = 12, CornerRadius = new CornerRadius(6), Background = Palette.Mist,
                Margin = new Thickness(0, 24, 0, 0), HorizontalAlignment = HorizontalAlignment.Left, ClipToBounds = true
            };
            progressMover = new Border
            {
                Width = 132, Height = 12, CornerRadius = new CornerRadius(6),
                HorizontalAlignment = HorizontalAlignment.Left,
                Background = new LinearGradientBrush(Palette.CobaltBright.Color, Palette.Coral.Color, 0)
            };
            progressShift = new TranslateTransform(0, 0);
            progressMover.RenderTransform = progressShift;
            progressTrack.Child = progressMover;
            content.Children.Add(progressTrack);
            var hint = TextBlock("文件很少，很快就能完成。请不要关闭窗口。", 12.5, Palette.Muted, FontWeights.Normal, 0);
            hint.Margin = new Thickness(1, 22, 0, 0);
            content.Children.Add(hint);
            view.Children.Add(content);
            return view;
        }

        private Grid BuildFinishView()
        {
            var view = MakeView();
            var content = new StackPanel();
            var eyebrow = new StackPanel { Orientation = Orientation.Horizontal, Height = 34 };
            eyebrow.Children.Add(Dot(Palette.Coral, 8));
            finishEyebrow = TextBlock("安装完成", 12.5, Palette.Ink, FontWeights.Bold, 0, new Thickness(9, 0, 0, 0));
            eyebrow.Children.Add(finishEyebrow);
            content.Children.Add(eyebrow);
            var title = StackPanel(TextBlock("装好了。", 64, Palette.Ink, FontWeights.Normal, 0), display,
                TextBlock("安静一点。", 64, Palette.Ink, FontWeights.Normal, 0), display);
            title.Margin = new Thickness(-1, 18, 0, 0);
            content.Children.Add(title);
            finishSubtitle = TextBlock("汐屿已经准备就绪。\n它会在需要时出现，其余时间退到一边。", 15.3, Palette.Slate, FontWeights.Normal, 8);
            finishSubtitle.Margin = new Thickness(1, 15, 0, 0);
            content.Children.Add(finishSubtitle);
            var accent = new Border
            {
                Width = 64, Height = 6, CornerRadius = new CornerRadius(3), Background = Palette.Butter,
                HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(1, 38, 0, 0)
            };
            content.Children.Add(accent);
            var launch = new Button { Style = MakePrimaryButtonStyle(), Height = 64, Width = 304, IsDefault = true };
            System.Windows.Automation.AutomationProperties.SetName(launch, "打开汐屿");
            var launchGrid = new Grid { Margin = new Thickness(25, 0, 10, 0) };
            launchGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            launchGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(42) });
            openLabel = TextBlock("打开汐屿", 18, Palette.WhiteWarm, FontWeights.Bold, 0);
            openLabel.VerticalAlignment = VerticalAlignment.Center;
            launchGrid.Children.Add(openLabel);
            var accentCircle = new Border { Width = 40, Height = 40, CornerRadius = new CornerRadius(20), Background = Palette.Butter, VerticalAlignment = VerticalAlignment.Center };
            var launchIcon = VectorIcon("M5 12 H19 M13 6 L19 12 L13 18", Palette.Ink, 17, 2.25);
            launchIcon.HorizontalAlignment = HorizontalAlignment.Center;
            launchIcon.VerticalAlignment = VerticalAlignment.Center;
            accentCircle.Child = launchIcon;
            Grid.SetColumn(accentCircle, 1);
            launchGrid.Children.Add(accentCircle);
            launch.Content = launchGrid;
            launch.Click += delegate { LaunchInstalled(); };
            var done = new Button { Style = MakeOutlineButtonStyle(), Height = 64, Width = 84, Content = "完成" };
            done.Click += delegate { Close(); };
            var actions = new Grid { Margin = new Thickness(0, 42, 0, 0), Width = 400, HorizontalAlignment = HorizontalAlignment.Left };
            actions.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(304) });
            actions.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            actions.Children.Add(launch);
            Grid.SetColumn(done, 1);
            done.HorizontalAlignment = HorizontalAlignment.Right;
            actions.Children.Add(done);
            content.Children.Add(actions);
            var fine = TextBlock("免费开源 · MIT 许可  ·  随时可以从系统设置中卸载", 11.3, Palette.Muted, FontWeights.Normal, 0);
            fine.Margin = new Thickness(1, 25, 0, 0);
            content.Children.Add(fine);
            view.Children.Add(content);
            return view;
        }

        private Grid BuildErrorView()
        {
            var view = MakeView();
            var content = new StackPanel();
            content.Children.Add(Eyebrow("安装未完成", Palette.Coral));
            var title = StackPanel(TextBlock("差一点。", 64, Palette.Ink, FontWeights.Normal, 0), display,
                TextBlock("再试一次？", 64, Palette.Ink, FontWeights.Normal, 0), display);
            title.Margin = new Thickness(-1, 18, 0, 0);
            content.Children.Add(title);
            errorMessage = TextBlock("", 15.3, Palette.Slate, FontWeights.Normal, 8);
            errorMessage.TextWrapping = TextWrapping.Wrap;
            errorMessage.MaxWidth = 392;
            errorMessage.Margin = new Thickness(1, 17, 0, 0);
            content.Children.Add(errorMessage);
            var accent = new Border
            {
                Width = 64, Height = 6, CornerRadius = new CornerRadius(3), Background = Palette.Butter,
                HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(1, 38, 0, 0)
            };
            content.Children.Add(accent);
            var retry = new Button { Style = MakePrimaryButtonStyle(), Height = 64, Width = 304, IsDefault = true, Content = PrimaryContent("再试一次") };
            System.Windows.Automation.AutomationProperties.SetName(retry, "再试一次");
            retry.Click += delegate { ShowView(startView); SetError(""); pathBox.Focus(); };
            var close = new Button { Style = MakeOutlineButtonStyle(), Height = 64, Width = 84, Content = "关闭" };
            close.Click += delegate { Close(); };
            var actions = new Grid { Margin = new Thickness(0, 38, 0, 0), Width = 400, HorizontalAlignment = HorizontalAlignment.Left };
            actions.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(304) });
            actions.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            actions.Children.Add(retry);
            Grid.SetColumn(close, 1);
            close.HorizontalAlignment = HorizontalAlignment.Right;
            actions.Children.Add(close);
            content.Children.Add(actions);
            var tip = TextBlock("安装位置没有被改动，已有文件会保留。", 11.5, Palette.Muted, FontWeights.Normal, 0);
            tip.Margin = new Thickness(1, 25, 0, 0);
            content.Children.Add(tip);
            view.Children.Add(content);
            return view;
        }

        private static string GetInitialPath()
        {
            try
            {
                using (RegistryKey key = Registry.CurrentUser.OpenSubKey(UninstallKey, false))
                {
                    if (key != null)
                    {
                        string existing = key.GetValue("InstallLocation") as string;
                        if (!string.IsNullOrWhiteSpace(existing)) return existing;
                    }
                }
            }
            catch { }
            return System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", "Xiyu");
        }

        private void LoadInstallPreferences()
        {
            bool freshDesktop = true;
            bool autoStart = false;
            try
            {
                using (RegistryKey run = Registry.CurrentUser.OpenSubKey(RunKey, false))
                {
                    if (run != null && run.GetValue("Daozai") != null) autoStart = true;
                }
                using (RegistryKey uninstall = Registry.CurrentUser.OpenSubKey(UninstallKey, false))
                {
                    if (uninstall != null && uninstall.GetValue("InstallLocation") is string)
                    {
                        string desktop = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "汐屿.lnk");
                        freshDesktop = File.Exists(desktop);
                    }
                }
            }
            catch { }
            desktopBox.IsChecked = freshDesktop;
            autoStartBox.IsChecked = autoStart;
        }

        private void OnLoaded(object sender, RoutedEventArgs e)
        {
            if (debugMode == "--preview-progress")
            {
                ShowView(progressView, false);
                return;
            }
            if (debugMode == "--preview-finish")
            {
                installed = true;
                installedAt = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", "Xiyu");
                ShowView(finishView, false);
                return;
            }
            if (debugMode == "--preview-finish-long")
            {
                installed = true;
                installedAt = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", "Xiyu");
                finishSubtitle.Text = "汐屿已经准备就绪。\n如果再想起它，右下角托盘里见。";
                ShowView(finishView, false);
                return;
            }
            if (debugMode == "--preview-error")
            {
                ShowView(errorView, false);
                return;
            }
            ShowView(startView, true);
            if (debugMode != "--preview-start") pathBox.Focus();
        }

        private void ShowView(Grid view, bool animate = true)
        {
            if (activeView != null && activeView != view) activeView.Visibility = Visibility.Collapsed;
            StopProgress();
            activeView = view;
            foreach (Grid candidate in new Grid[] { startView, progressView, finishView, errorView })
            {
                if (candidate == null) continue;
                candidate.BeginAnimation(OpacityProperty, null);
                candidate.RenderTransform = Transform.Identity;
            }
            view.Visibility = Visibility.Visible;
            if (!animate || !animations)
            {
                view.Opacity = 1;
                view.RenderTransform = Transform.Identity;
            }
            else
            {
                var shift = new TranslateTransform(0, 15);
                view.RenderTransform = shift;
                view.Opacity = 0;
                var ease = new CubicEase { EasingMode = EasingMode.EaseOut };
                var fade = new DoubleAnimation(0, 1, TimeSpan.FromMilliseconds(480)) { EasingFunction = ease };
                var rise = new DoubleAnimation(15, 0, TimeSpan.FromMilliseconds(620)) { EasingFunction = ease };
                view.BeginAnimation(OpacityProperty, fade);
                shift.BeginAnimation(TranslateTransform.YProperty, rise);
            }
            if (view == progressView) StartProgress();
        }

        private void StartProgress()
        {
            if (!animations) { progressShift.X = 168; return; }
            var slideAnimation = new DoubleAnimation(0, 268, TimeSpan.FromSeconds(1.25))
            {
                AutoReverse = true, RepeatBehavior = RepeatBehavior.Forever,
                EasingFunction = new QuadraticEase { EasingMode = EasingMode.EaseInOut }
            };
            progressShift.BeginAnimation(TranslateTransform.XProperty, slideAnimation);
        }

        private void StopProgress()
        {
            if (progressShift != null) progressShift.BeginAnimation(TranslateTransform.XProperty, null);
        }

        private void BrowseClicked(object sender, RoutedEventArgs e)
        {
            if (busy) return;
            using (var dialog = new System.Windows.Forms.FolderBrowserDialog())
            {
                dialog.Description = "选择汐屿的安装文件夹";
                dialog.ShowNewFolderButton = true;
                string current = NormalizeInput(pathBox.Text);
                try
                {
                    if (current.Length > 0 && Directory.Exists(current)) dialog.SelectedPath = current;
                    else if (current.Length > 0)
                    {
                        string parent = System.IO.Path.GetDirectoryName(current.TrimEnd('\\'));
                        if (!string.IsNullOrEmpty(parent) && Directory.Exists(parent)) dialog.SelectedPath = parent;
                    }
                }
                catch { }
                if (dialog.ShowDialog() == System.Windows.Forms.DialogResult.OK)
                {
                    pathBox.Text = dialog.SelectedPath;
                    SetError("");
                }
            }
        }

        private string NormalizeInput(string value)
        {
            if (value == null) return "";
            string result = value.Trim();
            if (result.Length >= 2 && result[0] == '"' && result[result.Length - 1] == '"') result = result.Substring(1, result.Length - 2).Trim();
            return result;
        }

        private string ValidatePath(string value)
        {
            if (value.Length == 0) return "请先选择一个安装位置。";
            if (value == "/" || value == "\\") return "请选一个文件夹，而不是磁盘根目录。";
            try
            {
                string full = System.IO.Path.GetFullPath(value);
                string root = System.IO.Path.GetPathRoot(full);
                if (full.TrimEnd('\\') == root.TrimEnd('\\')) return "请选一个文件夹，而不是磁盘根目录。";
                if (full.IndexOfAny(System.IO.Path.GetInvalidPathChars()) >= 0) return "这个路径里有无法使用的字符，请重新选择。";
                string trimmed = full.TrimEnd('\\');
                string name = System.IO.Path.GetFileName(trimmed);
                if (string.IsNullOrEmpty(name)) return "请选一个完整的安装文件夹。";
            }
            catch { return "这个路径无法识别，请重新选择。"; }
            return "";
        }

        private void SetError(string message)
        {
            if (errorLine == null) return;
            errorLine.Text = message ?? "";
            if (pathField != null) pathField.BorderBrush = message.Length > 0 ? Palette.Solid("#C24E39") : Palette.Line;
        }

        private void InstallClicked(object sender, RoutedEventArgs e)
        {
            if (busy) return;
            string destination = NormalizeInput(pathBox.Text);
            string invalid = ValidatePath(destination);
            if (invalid.Length > 0)
            {
                SetError(invalid);
                pathBox.Focus();
                return;
            }
            SetError("");
            if (IsAppRunning())
            {
                ShowInstallError("汐屿正在运行。\n请先从右下角的托盘退出汐屿，然后再试一次。");
                return;
            }
            requestedPath = System.IO.Path.GetFullPath(destination).TrimEnd('\\');
            busy = true;
            closeButton.IsEnabled = false;
            browseButton.IsEnabled = false;
            pathBox.IsEnabled = false;
            ShowView(progressView, true);
            StartEngine(requestedPath, desktopBox.IsChecked == true, autoStartBox.IsChecked == true);
        }

        private void StartEngine(string destination, bool createDesktop, bool enableAutoStart)
        {
            string arguments = "/S /DESKTOP=" + (createDesktop ? "1" : "0") +
                               " /AUTOSTART=" + (enableAutoStart ? "1" : "0") + " /D=" + destination;
            DateTime earliestFinish = DateTime.UtcNow.AddMilliseconds(1650);
            try
            {
                engine = new Process
                {
                    StartInfo = new ProcessStartInfo
                    {
                        FileName = SetupResources.BackendFile,
                        Arguments = arguments,
                        UseShellExecute = false,
                        CreateNoWindow = true,
                        WindowStyle = ProcessWindowStyle.Hidden,
                        WorkingDirectory = SetupResources.WorkDirectory
                    },
                    EnableRaisingEvents = true
                };
                engine.Start();
                var worker = new Thread(delegate()
                {
                    int code = -1;
                    try
                    {
                        engine.WaitForExit();
                        code = engine.ExitCode;
                    }
                    catch { code = -1; }
                    int remaining = (int)(earliestFinish - DateTime.UtcNow).TotalMilliseconds;
                    if (remaining > 0) Thread.Sleep(remaining);
                    Dispatcher.BeginInvoke((Action)delegate { OnInstallFinished(code); });
                });
                worker.IsBackground = true;
                worker.Start();
            }
            catch
            {
                OnInstallFinished(-1);
            }
        }

        private void OnInstallFinished(int code)
        {
            busy = false;
            if (code == 0)
            {
                installed = true;
                installedAt = null;
                try
                {
                    using (RegistryKey key = Registry.CurrentUser.OpenSubKey(UninstallKey, false))
                    {
                        if (key != null) installedAt = key.GetValue("InstallLocation") as string;
                    }
                }
                catch { }
                string exe = GetInstalledExecutable();
                if (!string.IsNullOrEmpty(exe) && File.Exists(exe))
                {
                    closeButton.IsEnabled = true;
                    closeButton.Visibility = Visibility.Visible;
                    ShowView(finishView, true);
                }
                else
                {
                    ShowInstallError("安装引擎结束了，但没有找到汐屿程序。\n请重新运行安装器。");
                }
            }
            else
            {
                string message = code == 2 || IsAppRunning()
                    ? "汐屿正在运行。\n请先从右下角的托盘退出汐屿，然后再试一次。"
                    : "安装没有完成。请确认安装位置可写，且汐屿没有在运行，然后再试一次。";
                ShowInstallError(message);
            }
        }

        private void ShowInstallError(string message)
        {
            busy = false;
            closeButton.IsEnabled = true;
            if (browseButton != null) browseButton.IsEnabled = true;
            if (pathBox != null) pathBox.IsEnabled = true;
            errorMessage.Text = message;
            ShowView(errorView, true);
        }

        private string GetInstalledExecutable()
        {
            if (!string.IsNullOrEmpty(installedAt))
            {
                string fromRegistry = System.IO.Path.Combine(installedAt, "xiyu.exe");
                if (File.Exists(fromRegistry)) return fromRegistry;
            }
            if (!string.IsNullOrEmpty(requestedPath))
            {
                string direct = System.IO.Path.Combine(requestedPath, "xiyu.exe");
                if (File.Exists(direct)) return direct;
                string dedicated = System.IO.Path.Combine(requestedPath, "Xiyu", "xiyu.exe");
                if (File.Exists(dedicated)) return dedicated;
            }
            return "";
        }

        private void LaunchInstalled()
        {
            string exe = GetInstalledExecutable();
            if (string.IsNullOrEmpty(exe) || !File.Exists(exe)) { ShowInstallError("没有找到已安装的汐屿。\n请重新运行安装器。"); return; }
            try
            {
                Process.Start(new ProcessStartInfo { FileName = exe, UseShellExecute = true, WorkingDirectory = System.IO.Path.GetDirectoryName(exe) });
                Close();
            }
            catch
            {
                ShowInstallError("汐屿安装好了，但这次没能打开。\n请从桌面或开始菜单手动打开它。");
            }
        }

        private static bool IsAppRunning()
        {
            foreach (string name in new string[] { "Local\\Xiyu.SingleInstance", "Local\\Daozai.SingleInstance" })
            {
                try
                {
                    using (Mutex.OpenExisting(name)) return true;
                }
                catch (WaitHandleCannotBeOpenedException) { }
                catch (UnauthorizedAccessException) { return true; }
            }
            try
            {
                foreach (Process process in Process.GetProcessesByName("xiyu"))
                    if (!process.HasExited) return true;
            }
            catch { }
            return false;
        }

        private void OnWindowKeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape && !busy)
            {
                e.Handled = true;
                Close();
            }
        }

        private void OnWindowClosing(object sender, CancelEventArgs e)
        {
            if (busy)
            {
                e.Cancel = true;
                return;
            }
            try { if (engine != null) engine.Dispose(); } catch { }
        }

        private void OnWindowClosed(object sender, EventArgs e)
        {
            SetupResources.Cleanup();
        }

        // ----- Type and control helpers ------------------------------------------------

        private Grid MakeView()
        {
            return new Grid
            {
                Margin = new Thickness(38, 34, 42, 22),
                Visibility = Visibility.Collapsed,
                Opacity = 0,
                HorizontalAlignment = HorizontalAlignment.Stretch,
                VerticalAlignment = VerticalAlignment.Stretch
            };
        }

        private TextBlock TextBlock(string value, double size, Brush color, FontWeight weight, double bottomMargin)
        {
            return TextBlock(value, size, color, weight, bottomMargin, new Thickness(0));
        }

        private TextBlock TextBlock(string value, double size, Brush color, FontWeight weight, double bottomMargin, Thickness margin)
        {
            var block = new TextBlock
            {
                Text = value, FontFamily = text, FontSize = size, Foreground = color, FontWeight = weight, Margin = margin
            };
            if (bottomMargin != 0) block.Margin = new Thickness(block.Margin.Left, block.Margin.Top, block.Margin.Right, block.Margin.Bottom + bottomMargin);
            TextOptions.SetTextFormattingMode(block, TextFormattingMode.Display);
            return block;
        }

        private StackPanel StackPanel(TextBlock first, FontFamily family, TextBlock second, FontFamily sameFamily)
        {
            var panel = new StackPanel { VerticalAlignment = VerticalAlignment.Top, HorizontalAlignment = HorizontalAlignment.Left };
            first.FontFamily = family;
            second.FontFamily = sameFamily;
            first.LineHeight = 58; first.LineStackingStrategy = LineStackingStrategy.BlockLineHeight;
            second.LineHeight = 58; second.LineStackingStrategy = LineStackingStrategy.BlockLineHeight;
            first.TextWrapping = TextWrapping.NoWrap;
            second.TextWrapping = TextWrapping.NoWrap;
            first.Margin = new Thickness(0);
            second.Margin = new Thickness(0);
            panel.Children.Add(first);
            panel.Children.Add(second);
            return panel;
        }

        private StackPanel Eyebrow(string label, Brush dotColor)
        {
            var panel = new StackPanel { Orientation = Orientation.Horizontal, Height = 34 };
            panel.Children.Add(Dot(dotColor, 8));
            panel.Children.Add(TextBlock(label, 12.5, Palette.Ink, FontWeights.Bold, 0, new Thickness(9, 0, 0, 0)));
            return panel;
        }

        private Ellipse Dot(Brush color, double diameter)
        {
            return new Ellipse { Width = diameter, Height = diameter, Fill = color, VerticalAlignment = VerticalAlignment.Center };
        }

        private Viewbox VectorIcon(string geometry, Brush stroke, double size, double thickness)
        {
            var path = new System.Windows.Shapes.Path
            {
                Data = Geometry.Parse(geometry), Stroke = stroke, StrokeThickness = thickness,
                StrokeStartLineCap = PenLineCap.Round, StrokeEndLineCap = PenLineCap.Round,
                StrokeLineJoin = PenLineJoin.Round, SnapsToDevicePixels = true
            };
            var viewbox = new Viewbox { Width = size, Height = size, Child = path, Stretch = Stretch.Uniform };
            return viewbox;
        }

        private object PrimaryContent(string label)
        {
            var grid = new Grid { Margin = new Thickness(25, 0, 10, 0) };
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(42) });
            var caption = TextBlock(label, 18, Palette.WhiteWarm, FontWeights.Bold, 0);
            caption.VerticalAlignment = VerticalAlignment.Center;
            grid.Children.Add(caption);
            var accent = new Border { Width = 40, Height = 40, CornerRadius = new CornerRadius(20), Background = Palette.Butter, VerticalAlignment = VerticalAlignment.Center };
            var arrow = VectorIcon("M5 12 H19 M13 6 L19 12 L13 18", Palette.Ink, 17, 2.25);
            arrow.HorizontalAlignment = HorizontalAlignment.Center;
            arrow.VerticalAlignment = VerticalAlignment.Center;
            accent.Child = arrow;
            Grid.SetColumn(accent, 1);
            grid.Children.Add(accent);
            return grid;
        }

        private CheckBox MakeCheckBox(string label)
        {
            var check = new CheckBox
            {
                Content = label, Style = MakeCheckBoxStyle(), FontFamily = text, FontSize = 14.5,
                Foreground = Palette.Ink, FontWeight = FontWeights.Medium, Cursor = Cursors.Hand
            };
            return check;
        }

        private SolidColorBrush WithAlpha(string hex, byte alpha)
        {
            Color color = (Color)ColorConverter.ConvertFromString(hex);
            var brush = new SolidColorBrush(Color.FromArgb(alpha, color.R, color.G, color.B));
            brush.Freeze();
            return brush;
        }

        // ----- Vector-ready control templates ------------------------------------------

        private static Style MakePrimaryButtonStyle()
        {
            string markup = @"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='Button'>
  <Border x:Name='face' Background='#1B43DB' CornerRadius='19' BorderBrush='Transparent' BorderThickness='2'>
    <Border.Effect>
      <DropShadowEffect Color='#0B1B59' BlurRadius='20' ShadowDepth='6' Direction='270' Opacity='0.22'/>
    </Border.Effect>
    <ContentPresenter HorizontalAlignment='Stretch' VerticalAlignment='Stretch'/>
  </Border>
  <ControlTemplate.Triggers>
    <Trigger Property='IsMouseOver' Value='True'><Setter TargetName='face' Property='Background' Value='#2149E4'/></Trigger>
    <Trigger Property='IsPressed' Value='True'><Setter TargetName='face' Property='Background' Value='#1132BA'/></Trigger>
    <Trigger Property='IsEnabled' Value='False'><Setter TargetName='face' Property='Opacity' Value='0.55'/></Trigger>
    <Trigger Property='IsKeyboardFocused' Value='True'><Setter TargetName='face' Property='BorderBrush' Value='#FFE188'/></Trigger>
  </ControlTemplate.Triggers>
</ControlTemplate>";
            var style = new Style(typeof(Button));
            style.Setters.Add(new Setter(Control.TemplateProperty, XamlReader.Parse(markup)));
            style.Setters.Add(new Setter(Control.CursorProperty, Cursors.Hand));
            style.Seal();
            return style;
        }

        private static Style MakeOutlineButtonStyle()
        {
            string markup = @"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='Button'>
  <Border x:Name='face' Background='#FFFCF5' CornerRadius='19' BorderBrush='#D8CFBB' BorderThickness='1.2'>
    <ContentPresenter HorizontalAlignment='Center' VerticalAlignment='Center'/>
  </Border>
  <ControlTemplate.Triggers>
    <Trigger Property='IsMouseOver' Value='True'><Setter TargetName='face' Property='Background' Value='#F3EBDD'/><Setter TargetName='face' Property='BorderBrush' Value='#BDB196'/></Trigger>
    <Trigger Property='IsPressed' Value='True'><Setter TargetName='face' Property='Background' Value='#EADFCB'/></Trigger>
    <Trigger Property='IsEnabled' Value='False'><Setter TargetName='face' Property='Opacity' Value='0.45'/></Trigger>
    <Trigger Property='IsKeyboardFocused' Value='True'><Setter TargetName='face' Property='BorderBrush' Value='#1B43DB'/></Trigger>
  </ControlTemplate.Triggers>
</ControlTemplate>";
            var style = new Style(typeof(Button));
            style.Setters.Add(new Setter(Control.TemplateProperty, XamlReader.Parse(markup)));
            style.Setters.Add(new Setter(Control.ForegroundProperty, Palette.Ink));
            style.Setters.Add(new Setter(Control.FontFamilyProperty, new FontFamily("Microsoft YaHei UI")));
            style.Setters.Add(new Setter(Control.FontSizeProperty, 14.5));
            style.Setters.Add(new Setter(Control.FontWeightProperty, FontWeights.Bold));
            style.Setters.Add(new Setter(Control.CursorProperty, Cursors.Hand));
            style.Seal();
            return style;
        }

        private static Style MakeQuietButtonStyle()
        {
            string markup = @"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='Button'>
  <Border x:Name='face' Background='#E7EDFF' CornerRadius='12' BorderBrush='Transparent' BorderThickness='1.3'>
    <ContentPresenter HorizontalAlignment='Center' VerticalAlignment='Center'/>
  </Border>
  <ControlTemplate.Triggers>
    <Trigger Property='IsMouseOver' Value='True'><Setter TargetName='face' Property='Background' Value='#D8E2FF'/></Trigger>
    <Trigger Property='IsPressed' Value='True'><Setter TargetName='face' Property='Background' Value='#C6D4FF'/></Trigger>
    <Trigger Property='IsEnabled' Value='False'><Setter TargetName='face' Property='Opacity' Value='0.48'/></Trigger>
    <Trigger Property='IsKeyboardFocused' Value='True'><Setter TargetName='face' Property='BorderBrush' Value='#1B43DB'/></Trigger>
  </ControlTemplate.Triggers>
</ControlTemplate>";
            var style = new Style(typeof(Button));
            style.Setters.Add(new Setter(Control.TemplateProperty, XamlReader.Parse(markup)));
            style.Setters.Add(new Setter(Control.ForegroundProperty, Palette.Cobalt));
            style.Setters.Add(new Setter(Control.BackgroundProperty, Brushes.Transparent));
            style.Setters.Add(new Setter(Control.CursorProperty, Cursors.Hand));
            style.Seal();
            return style;
        }

        private static Style MakeCircleButtonStyle()
        {
            string markup = @"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='Button'>
  <Border x:Name='face' Background='Transparent' CornerRadius='17' BorderBrush='Transparent' BorderThickness='1.5'>
    <ContentPresenter HorizontalAlignment='Center' VerticalAlignment='Center'/>
  </Border>
  <ControlTemplate.Triggers>
    <Trigger Property='IsMouseOver' Value='True'><Setter TargetName='face' Property='Background' Value='#F0E5D2'/></Trigger>
    <Trigger Property='IsPressed' Value='True'><Setter TargetName='face' Property='Background' Value='#E6D6BE'/></Trigger>
    <Trigger Property='IsKeyboardFocused' Value='True'><Setter TargetName='face' Property='BorderBrush' Value='#1B43DB'/></Trigger>
    <Trigger Property='IsEnabled' Value='False'><Setter TargetName='face' Property='Opacity' Value='0.3'/></Trigger>
  </ControlTemplate.Triggers>
</ControlTemplate>";
            var style = new Style(typeof(Button));
            style.Setters.Add(new Setter(Control.TemplateProperty, XamlReader.Parse(markup)));
            style.Setters.Add(new Setter(Control.CursorProperty, Cursors.Hand));
            style.Seal();
            return style;
        }

        private static Style MakeCheckBoxStyle()
        {
            string markup = @"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='CheckBox'>
  <Grid Background='Transparent'>
    <Grid.ColumnDefinitions>
      <ColumnDefinition Width='Auto'/><ColumnDefinition Width='*'/>
    </Grid.ColumnDefinitions>
    <Border x:Name='box' Width='22' Height='22' CornerRadius='7' Background='#FFFCF5' BorderBrush='#BDB8A8' BorderThickness='1.4' VerticalAlignment='Center'>
      <Path x:Name='tick' Data='M 1 5.0 L 4.4 8.4 L 11 1.6' Stroke='#FFF9EA' StrokeThickness='2.1' StrokeStartLineCap='Round' StrokeEndLineCap='Round' StrokeLineJoin='Round' Visibility='Collapsed' HorizontalAlignment='Center' VerticalAlignment='Center'/>
    </Border>
    <ContentPresenter Grid.Column='1' Margin='11,0,0,0' VerticalAlignment='Center' RecognizesAccessKey='True'/>
  </Grid>
  <ControlTemplate.Triggers>
    <Trigger Property='IsChecked' Value='True'>
      <Setter TargetName='box' Property='Background' Value='#1B43DB'/>
      <Setter TargetName='box' Property='BorderBrush' Value='#1B43DB'/>
      <Setter TargetName='tick' Property='Visibility' Value='Visible'/>
    </Trigger>
    <Trigger Property='IsMouseOver' Value='True'><Setter TargetName='box' Property='BorderBrush' Value='#1B43DB'/></Trigger>
    <MultiTrigger>
      <MultiTrigger.Conditions><Condition Property='IsKeyboardFocused' Value='True'/><Condition Property='IsChecked' Value='False'/></MultiTrigger.Conditions>
      <Setter TargetName='box' Property='BorderBrush' Value='#1B43DB'/>
    </MultiTrigger>
    <Trigger Property='IsEnabled' Value='False'><Setter TargetName='box' Property='Opacity' Value='0.5'/></Trigger>
  </ControlTemplate.Triggers>
</ControlTemplate>";
            var style = new Style(typeof(CheckBox));
            style.Setters.Add(new Setter(Control.TemplateProperty, XamlReader.Parse(markup)));
            style.Setters.Add(new Setter(Control.CursorProperty, Cursors.Hand));
            style.Seal();
            return style;
        }
    }
}
