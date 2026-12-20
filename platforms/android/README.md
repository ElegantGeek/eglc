# Android 分享适配

EGLC 是 Rust 核心，导出只负责把 `.jsonl` 写到 `<Config.dir>/exports`。
Android 上的“导出即分享”由这一层适配完成：`EgShare.share()` 把文件交给系统分享菜单。

```kotlin
val (path, count) = EgLog.exportDefault(handle, hostName = "MyApp") // 宿主 facade
if (EgShare.share(this, File(path.toString()))) {
    // 已弹出分享菜单
} else {
    // 没有可选目标：提示文件已保存在 path
}
```

落地三步：

1. 复制 `EgShare.kt` 到宿主工程。
2. 把 `manifest-snippet.xml` 里的 `<provider>` 放进 `AndroidManifest.xml`。
3. 把 `res/xml/eglc_file_paths.xml` 放进 `res/xml/`，按宿主自己的 `Config.dir` 调整 `path`。

`androidx.core:core-ktx` 提供 `FileProvider`；没有这个依赖时加一行即可。
