// 汐屿内嵌版本：停用独立的在线更新与自替换入口，仅保留宿主启动所需的兼容外壳。
// 原项目的版权与许可声明见同目录 NOTICE、LICENSE 与 UPSTREAM.md。
using System;
using System.Reflection;
using System.Windows.Forms;

[assembly: AssemblyVersion("1.2.1.0")]
[assembly: AssemblyProduct("圣诞桌面")]

internal sealed class AppUpdate
{
    internal static readonly Version Current = typeof(AppUpdate).Assembly.GetName().Version;

    internal Version Version
    {
        get { return Current; }
    }

    internal static AppUpdate Check()
    {
        return null;
    }

    internal static void Apply(string[] args)
    {
        // 该启动参数来自旧的自替换流程；汐屿不执行它。
    }

    internal void InstallOnExit(bool restart)
    {
        throw new NotSupportedException("当前版本不提供内置组件的在线更新。");
    }
}
