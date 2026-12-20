package dev.eg.eglc.share

import android.content.Context
import android.content.Intent
import androidx.core.content.FileProvider
import java.io.File

/**
 * EGLC 导出后的系统分享适配器。
 *
 * 只做一件事：把 [Core.export_default] 写出的 `.jsonl` 文件交给系统分享菜单，
 * 用户在菜单里选微信、QQ、文件管理器或邮件。文件命名、落盘位置仍由组件决定。
 *
 * 宿主前提：
 * 1. `AndroidManifest.xml` 声明 `EgShareProvider`（见同目录 manifest-snippet.xml）。
 * 2. `res/xml/eglc_file_paths.xml` 覆盖 `<Config.dir>/exports`。
 * 3. 调用方持有 `Core` 句柄，先导出拿到 `File`。
 */
object EgShare {
    /** 导出的日志是 JSON Lines。 */
    const val MIME = "application/x-ndjson"

    /** FileProvider authority，默认 `<applicationId>.fileprovider`。 */
    fun authority(context: Context): String = "${context.packageName}.fileprovider"

    /**
     * 弹出系统分享菜单。返回 false 表示没有可选目标（极简系统），调用方可回落到“另存为”。
     */
    fun share(context: Context, file: File, title: String = "分享日志"): Boolean {
        if (!file.isFile) return false
        val uri = FileProvider.getUriForFile(context, authority(context), file)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = MIME
            putExtra(Intent.EXTRA_STREAM, uri)
            putExtra(Intent.EXTRA_SUBJECT, file.name)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        val chooser = Intent.createChooser(send, title).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        return try {
            context.startActivity(chooser)
            true
        } catch (t: Throwable) {
            false
        }
    }
}
