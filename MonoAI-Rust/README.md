# MonoAI Rust Harness (Windows Native EXE + Android Native APK)

بازنویسی کامل **MonoAI Code Harness** با زبان **Rust** — بدون HTML، بدون WebView، بدون مرورگر، بدون خطای CORS و بدون لگ!

## معماری پروژه (Cargo Workspace)
- `crates/monoai-core`: هسته مشترک ۱۰۰٪ Rust شامل:
  - کلاینت بومی HTTPS با `ureq` + `rustls` (اتصال مستقیم به **NVIDIA NIM**, Google AI با خودترمیمی مدل، OpenAI, DeepSeek, OpenRouter, Groq, Anthropic, xAI, Bionic, Ollama و Custom — **صفر خطای CORS!**)
  - موتور هارنس کدنویسی: Repo Map، پچ جراحی `SEARCH/REPLACE` با Diff رنگی، Static Lint خودکار، حالت‌های `Agent / Plan / Review / Chat`، چک‌پوینت و بازگشت آنی، مدیریت کامل پروژه‌ها و چت‌ها (ساخت، ویرایش، ستاره، حذف).
  - لایه JNI (`libmonoai_core.so`) برای اتصال مستقیم اندروید به Rust.
- `crates/monoai-desktop`: اپلیکیشن بومی ویندوز (`MonoAI.exe`) با `eframe/egui` (تم مشکی سوخته و خاکستری، اجرای ۶۰–۱۲۰ فریم با مصرف رم پایین، انتخاب پوشه واقعی دیسک، ترمینال بومی ویندوز، و شکل‌دهنده داخلی حروف فارسی).
- `crates/monoai-cli`: نسخه ترمینالی فوق‌سریع برای Windows Terminal و Android Termux.
- `android/`: اپلیکیشن بومی اندروید (بدون WebView و بدون لگ) متصل به `libmonoai_core.so` از طریق `cargo-ndk`.

---

## گرفتن خروجی هم‌زمان `MonoAI.exe` و `MonoAI-Rust.apk` با GitHub Actions
1. محتویات پوشه `MonoAI-Rust` (به‌همراه پوشه مخفی `.github`) را در ریپازیتوری گیت‌هاب خود آپلود/Push کنید.
2. وارد تب **Actions** شوید و روی ورک‌فلو **`Build MonoAI Rust (Windows EXE + Android APK)`** بروید.
3. پس از پایان بیلد، هر دو فایل آماده نصب در بخش **Artifacts** در دسترس شما هستند:
   - **`MonoAI-Windows-EXE`** → فایل اجرایی واقعی و مستقل **`MonoAI.exe`**
   - **`MonoAI-Android-APK`** → فایل نصب بومی اندروید **`MonoAI-Rust.apk`**

## بیلد محلی روی ویندوز (اگر Rust نصب دارید)
```powershell
cargo build --release -p monoai-desktop
.\target\release\monoai-desktop.exe
```
