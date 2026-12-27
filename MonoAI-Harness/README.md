# MonoAI Code Harness v2 (Windows + Android)

هارنس هوشمند کدنویسی **MonoAI** (در سطح Claude Code / DeepSeek Harness) طراحی‌شده با تم **مشکی سوخته و خاکستری شیشه‌ای** برای اینکه حتی با مدل‌های معمولی و سبک (مثل Gemini Flash، DeepSeek Chat، Llama 3.3، Qwen Coder، GPT-4o-mini یا مدل‌های لوکال Bionic و Ollama) کدهای تمیز، چندفایلی و بدون خطا تولید کنید.

---

## اجرای فوری روی ویندوز (Windows)
1. **روش سریع:** روی `windows/Launch-MonoAI.bat` دوبار کلیک کنید تا MonoAI در پنجره اختصاصی App Mode باز شود.
2. **ساخت فایل `MonoAI.exe` با آیکون اختصاصی (`ps2exe`):**
   در PowerShell داخل پوشه `windows` اجرا کنید:
   ```powershell
   .\Build-EXE-ps2exe.ps1
   ```
   فایل `MonoAI.exe` کنار `monoai.html` ساخته می‌شود.
3. **اتصال به پوشه واقعی هارد دیسک (Windows):**
   در پنل سمت راست روی **Open Folder** کلیک کنید تا ایجنت مستقیم روی فایل‌های واقعی پوشه پروژه شما بخواند و ویرایش کند.

---

## ساخت فایل نصب اندروید (APK) — بدون خطا
1. محتویات پوشه `MonoAI-Harness` (به‌همراه پوشه مخفی `.github`) را در یک ریپازیتوری جدید GitHub آپلود کنید.
2. در تب **Actions** روی **Build MonoAI Harness APK** بروید (تمام خطاهای قبلی `kotlin-bom` و `MainActivity.java` از پیش برطرف شده‌اند).
3. پس از ۲ دقیقه فایل **`MonoAI-Harness-APK`** را از بخش Artifacts دانلود و نصب کنید.

---

## فعال‌سازی ترمینال واقعی و اجرای دستورات (اختیاری — ویندوز و Termux موبایل)
در پوشه پروژه خود (روی ویندوز یا در **Termux** گوشی اندروید) این دستور را بزنید:
```bash
python windows/monoai-bridge.py --port 4731
```
سپس در برنامه MonoAI وارد تب **Terminal** شوید و روی **Connect** کلیک کنید. حالا ایجنت می‌تواند پس از تأیید شما، دستورات واقعی (`python`, `git`, `pytest`, `node`, `npm`, `cargo`) اجرا کند و فایل‌ها را مستقیم با دیسک همگام سازد.
