<p align="center">
  <img src="resources/logo.svg" width="96" height="96" alt="Nakhla Task">
</p>

<h1 align="center">Nakhla Task</h1>

<p align="center">
  <b>مدير مهام خفيف وسريع لويندوز 10 و 11، بالعربية والإنجليزية</b><br>
  A light, fast task manager for Windows 10 and 11, in Arabic and English
</p>

<p align="center">
  <a href="https://github.com/mr-kateba/nakhla-task/releases/latest"><b>⬇ تنزيل | Download</b></a> ·
  <a href="#english">English</a> ·
  <a href="PRIVACY.md">الخصوصية</a> ·
  <a href="LICENSE">AGPL-3.0</a>
</p>

![العمليات](docs/screenshots/processes-ar.png)

<div dir="rtl">

## وش يسوي

| الصفحة | وش تلقى فيها |
|---|---|
| **العمليات** | كل البرامج الشغّالة حسب التطبيق أو الشجرة أو القائمة، مع البحث وإنهاء العملية وتغيير أولويتها وأنويتها |
| **الأداء** | المعالج لكل نواة، والذاكرة، والأقراص، والشبكة، وكرت الشاشة، برسوم حيّة |
| **السجل** | ارجع لأي وقت وشوف وش كان يستهلك جهازك |
| **الخدمات** | تشغيل خدمات ويندوز وإيقافها وتغيير نوع بدئها |
| **بدء التشغيل** | تحكم في البرامج اللي تشتغل مع ويندوز |
| **الاتصالات** | أي برنامج متصل بالإنترنت، وأي منفذ مفتوح |

| | |
|---|---|
| ![الأداء](docs/screenshots/performance-ar.png) | ![السجل](docs/screenshots/history-ar.png) |
| ![الاتصالات](docs/screenshots/connections-ar.png) | ![الوضع الفاتح](docs/screenshots/processes-light-ar.png) |

## التنزيل والتثبيت

يحتاج ويندوز 10 (22H2) أو ويندوز 11، بنظام 64 بت.

1. افتح [صفحة آخر إصدار](https://github.com/mr-kateba/nakhla-task/releases/latest).
2. نزّل واحداً من الملفين:

   | الملف | لمن |
   |---|---|
   | `Nakhla-Task_1.0.0_x64-setup.exe` | **الأنسب لأغلب الناس.** يثبّت البرنامج ويضيفه لقائمة ابدأ |
   | `Nakhla-Task_1.0.0_x64.exe` | نسخة محمولة، تشتغل مباشرة بدون تثبيت |

3. شغّل الملف. البرنامج غير موقّع رقمياً، فممكن يظهر تنبيه SmartScreen: اضغط **مزيد من المعلومات** ثم **تشغيل على أي حال**. نزّله من هذي الصفحة فقط.

تقدر تتأكد من سلامة الملف بمقارنته مع `SHA256SUMS.txt` المرفق مع الإصدار:

</div>

```powershell
Get-FileHash .\Nakhla-Task_1.0.0_x64-setup.exe
```

<div dir="rtl">

## طريقة الاستخدام

- **تقفل برنامجاً معلّقاً:** من صفحة العمليات، اضغط عليه بالزر الأيمن ثم اختر «إنهاء المهمة».
- **تبحث:** اضغط `Ctrl+F` في أي صفحة.
- **تعرف صاحب نافذة:** اسحب زر علامة التصويب من أعلى البرنامج وأفلته على النافذة.
- **ملف ما يرضى ينحذف؟** اسحب الملف إلى نافذة البرنامج، ويطلع لك مين يستخدمه.
- **تعرف سبب بطء صار قبل ساعة:** افتح صفحة السجل وارجع للوقت.
- **تغيّر اللغة أو المظهر:** من الإعدادات.

### مزايا اختيارية

كلها مغلقة افتراضياً، وتفتحها من **الإعدادات ← الأذونات**. تحتاج إذن المسؤول، والأفضل معها نسخة التثبيت:

- **الخدمة ذات الامتيازات:** تنفّذ الأوامر اللي تحتاج صلاحيات بدون ما يسألك ويندوز كل مرة.
- **استبدال مدير المهام:** يخلي `Ctrl+Shift+Esc` يفتح Nakhla Task. تقدر ترجع مدير مهام ويندوز في أي وقت.
- **مستشعرات النواة:** حرارة المعالج وطاقته، وتثبّت برنامج التشغيل PawnIO من موقعه الرسمي.

## أسئلة سريعة

**كيف أحدّثه؟** البرنامج ما يبحث عن تحديثات. نزّل الإصدار الجديد من هذي الصفحة وثبّته فوق القديم.

**كيف أحذفه؟** من إعدادات ويندوز ← التطبيقات. لو تستخدم النسخة المحمولة وفعّلت مزايا اختيارية، استخدم أولاً «إزالة النسخة المحمولة» من الإعدادات ← الأذونات، ثم احذف الملف.

**هل يرسل بياناتي؟** لا. التفاصيل في [الخصوصية](PRIVACY.md).

**قد إيش حجمه؟** ملف البرنامج حوالي 33 ميجا، والأصل اللي بُني عليه حوالي 64.

**لقيت مشكلة؟** [افتح بلاغاً](https://github.com/mr-kateba/nakhla-task/issues) واكتب نسخة ويندوز وخطوات المشكلة.

## البناء من المصدر

يحتاج Rust 1.100 وأدوات Visual Studio C++ و Node.js، و NSIS 3.13 لملف التثبيت:

</div>

```sh
node scripts/build.mjs              # target/release/nakhla-task.exe
node scripts/build.mjs --installer  # + ملف التثبيت
```

<div dir="rtl">

## الأصل والرخصة

Nakhla Task نسخة معدّلة من [Argus](https://github.com/Ray-lea/Argus) 0.9.2 (الإيداع `96e4fb6`)، وحقوق العمل الأصلي لمطوّريه. عدّلها استوديو نخلة في ديسمبر 2026: العربية والإنجليزية فقط، وهوية وألوان جديدة، وبناء أصغر، وحذف التحديث التلقائي وبعض المزايا الإضافية والملفات غير اللازمة للبناء.

الرخصة [AGPL-3.0-or-later](LICENSE)، ورخص المكتبات في [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

</div>

---

## English

Nakhla Task shows what your PC is doing and lets you act on it: processes by app, tree or list; live CPU, memory, disk, network and GPU charts; a history you can go back through; services, startup apps, and network connections.

**Install.** Windows 10 22H2 or Windows 11, 64-bit. From the [latest release](https://github.com/mr-kateba/nakhla-task/releases/latest), take `…_x64-setup.exe` (recommended) or the portable `…_x64.exe`. The files are not code-signed, so SmartScreen may warn: choose **More info**, then **Run anyway**. Checksums are in `SHA256SUMS.txt`.

**Tips.** `Ctrl+F` searches the current page. Drag the crosshair button onto a window to find its process. Drop a file onto the window to see what is using it. The privileged service, Task Manager replacement and kernel sensors are optional and off by default, under Settings → Permissions.

**Updates.** The app does not check for updates; install a new release over the old one.

**Origin and license.** Nakhla Task is a modified version of [Argus](https://github.com/Ray-lea/Argus) 0.9.2 (commit `96e4fb6`), © Argus contributors. Changed by Nakhla Studio in December 2026: Arabic and English only, a new identity and colours, a smaller build, and automatic updates, some extra features and files not needed for the build removed. Licensed under [AGPL-3.0-or-later](LICENSE).
