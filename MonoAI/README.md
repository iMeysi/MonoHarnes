# MonoAI Harness v3.7 (Android APK + Windows EXE)

نسخه کامل **MonoAI Harness & Simple Chat** با رابط کاربری مشکی سوخته و شیشه‌ای، لوگوی هندسی متحرک (اسپلش)، کنترل‌های عددی **Effects (`Off / 1x..10x`)** و **Effort (`1x..10x`)**، انیمیشن‌های **Thinking** و **Typing**، پشتیبانی کامل از **راست‌چین فارسی (`FA / EN`)** و موتور شبکه بومی **بدون CORS**.

## رفع کامل مشکل ریکوئست روی موبایل (Android)
در نسخه اندروید، تمام درخواست‌های API (NVIDIA NIM، Google AI، OpenAI، DeepSeek، OpenRouter، Groq، Anthropic، xAI، Bionic، Ollama و Custom) به‌صورت مستقیم از طریق **`AndroidBridge.httpRequestStream`** (موتور بومی `HttpURLConnection` جاوا با پشتیبانی از **Streaming زنده SSE**، **GZIP**، **VPN/Proxy سیستم اندروید** و بدون محدودیت CORS) انجام می‌شوند.

## گرفتن خروجی APK و EXE از GitHub Actions
1. فایل ZIP را Extract کنید و محتویات پوشه `MonoAI` (به‌همراه پوشه مخفی `.github`) را در ریپازیتوری گیت‌هاب Push کنید.
2. وارد تب **Actions** شوید و ورک‌فلو **`Build MonoAI (Android APK + Windows EXE)`** را اجرا کنید.
3. از بخش **Artifacts** دانلود کنید:
   - **`MonoAI-Android-APK`** → فایل نصب اندروید **`MonoAI-Android.apk`**
   - **`MonoAI-Windows-EXE`** → بسته قابل‌حمل ویندوز شامل **`MonoAI.exe`** + `monoai.html` + اسکریپت‌های پل محلی.
