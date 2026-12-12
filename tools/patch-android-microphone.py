#!/usr/bin/env python3
"""Apply the app-origin microphone permission gate to dx-generated Wry Kotlin."""
from pathlib import Path
import sys

if len(sys.argv) != 2:
    raise SystemExit("Usage: patch-android-microphone.py <generated-android-app-root>")

src = Path(sys.argv[1]) / "app/src/main/kotlin/dev/dioxus/main"
chrome = src / "RustWebChromeClient.kt"
activity = src / "WryActivity.kt"


def replace_once(path: Path, old: str, new: str) -> None:
    text = path.read_text(encoding="utf-8")
    if new in text:
        return
    if text.count(old) != 1:
        raise SystemExit(f"Unexpected generated Wry source; refusing to patch {path.name}")
    path.write_text(text.replace(old, new), encoding="utf-8")


replace_once(
    activity,
    "import android.webkit.WebView\n",
    "import android.webkit.WebView\nimport android.net.Uri\n",
)
replace_once(
    activity,
    "    fun setWebView(webView: RustWebView) {\n",
    """    /** Wry maps the Dioxus entry URL dioxus://index.html/ to https://dioxus.index.html/. */
    fun isTrustedApplicationOrigin(origin: Uri): Boolean =
        origin.scheme == "https" && origin.host == "dioxus.index.html" && (origin.port == -1 || origin.port == 443)

    fun setWebView(webView: RustWebView) {
""",
)
replace_once(
    chrome,
    "  override fun onPermissionRequest(request: PermissionRequest) {\n",
    """  override fun onPermissionRequest(request: PermissionRequest) {
    // Deny microphone access from remote/third-party origins before requesting OS permission.
    if (request.resources.contains(PermissionRequest.RESOURCE_AUDIO_CAPTURE) &&
        !activity.isTrustedApplicationOrigin(request.origin)) {
      request.deny()
      return
    }
""",
)
