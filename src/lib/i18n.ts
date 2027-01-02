import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import { getDirection, type AppLocale } from './locale';

const resources = {
  ar: {
    translation: {
      appName: 'دكانة',
      nav: {
        label: 'التنقل الرئيسي',
        home: 'الرئيسية',
        status: 'حالة الهيكل',
      },
      language: {
        label: 'اللغة',
        ar: 'العربية',
        en: 'English',
      },
      home: {
        title: 'الهيكل الأساسي',
        description: 'واجهة فارغة تدعم العربية والإنجليزية وتعمل بالكامل دون إنترنت.',
      },
      status: {
        title: 'معلومات التشغيل',
        description: 'إعدادات الاتجاه والخط والأرقام المطبقة حالياً.',
      },
      server: {
        label: 'الخادم المحلي',
        loading: 'جارٍ التحقق من حالة الخادم…',
        running: 'يعمل على هذا الجهاز فقط',
        unavailable: 'الخادم المحلي غير متاح. أعد تشغيل دكانة للتحقق من جديد.',
      },
      database: {
        label: 'قاعدة البيانات المحلية المحمية',
        pending: 'جارٍ تنفيذ العملية…',
        hideKey: 'إخفاء المفتاح',
        loading: 'جارٍ التحقق من قاعدة البيانات…',
        setup_required: 'تحتاج قاعدة البيانات إلى إعداد أولي.',
        confirmation_required: 'احفظ مفتاح استعادة البيانات قبل المتابعة.',
        ready: 'قاعدة البيانات جاهزة ومشفرة.',
        recovery_required: 'تحتاج قاعدة البيانات إلى الاستعادة أو التحقق.',
        initialize: 'إعداد قاعدة بيانات جديدة',
        restore: {
          title: 'استعادة نسخة احتياطية',
          warning:
            'ستستبدل الاستعادة كل البيانات الحالية. ستخرج السجلات الأحدث من البيانات النشطة وستبقى فقط في نسخة الأمان الاحتياطية.',
          archive: 'مسار ملف النسخة الاحتياطية',
          key: 'مفتاح الاستعادة',
          target: 'مسار مجلد نسخة الأمان (اختياري)',
          confirm: 'أؤكد استبدال البيانات الحالية بالكامل.',
          pending: 'جارٍ التحقق والاستعادة. يرجى الانتظار.',
          cancel: 'إلغاء',
          exceptionalWarning:
            'تعذرت قراءة البيانات الحالية، لذلك لا يمكن إنشاء نسخة أمان موثقة. ستُنسخ الملفات كما هي إلى مجلد يبدأ بالاسم preserved-unreadable قبل الاستبدال. هذه النسخة الخام ليست نسخة أمان احتياطية موثقة وقد يتعذر استرجاع البيانات منها.',
          preservationTarget: 'مسار مجلد حفظ الملفات الحالية (اختياري)',
          exceptionalConfirm: 'أفهم أن الملفات المحفوظة قد لا يمكن استرجاعها وأؤكد استبدال البيانات الحالية.',
        },
        showKey: 'عرض مفتاح الاستعادة للإعداد',
        saved: 'حفظت مفتاح استعادة البيانات في مكان آمن خارج هذا الجهاز.',
        confirm: 'تأكيد الحفظ',
        schema: 'إصدار بنية البيانات',
        retry: 'إعادة التحقق',
        recoveryGuidance:
          'لم تتم إعادة تهيئة قاعدة البيانات تلقائياً ولن يُسمح بالوصول الجزئي. أعد التحقق بعد معالجة السبب. وعند ظهور خيار الاستعادة يمكنك استعادة نسخة أمان أو نسخة احتياطية.',
        diagnosticCode: 'رمز التشخيص:',
        lossRisk:
          'احفظ المفتاح في مكان آمن خارج هذا الجهاز. فقدان الوصول إلى مفتاح الجهاز ومفتاح استعادة البيانات معاً قد يجعل الاستعادة مستحيلة.',
        trust:
          'التشفير يحمي البيانات المخزنة. لا يحميها من اختراق نظام التشغيل أثناء تشغيله أو من أشخاص يستخدمون حساب النظام نفسه أو من هجمات الشبكة. حساب نظام التشغيل هو حد الثقة حالياً، ولا تتحقق دكانة من هوية صاحب المتجر قبل إصدار لاحق.',
        auditTrust:
          'التطبيق يضيف إلى سجل التدقيق فقط، ولا يعدّل ما فيه أو يحذفه. لكن من يملك الوصول إلى ملف قاعدة البيانات ومفتاحها يستطيع تغيير السجل من خارج التطبيق.',
        oldBackups:
          'تبقى كل نسخة احتياطية قابلة للاستعادة بمفتاح استعادة البيانات الخاص بها، فاحتفظ بالمفاتيح القديمة. لا يتوفر في هذا الإصدار تبديل المفاتيح أو إلغاؤها.',
        lostKey: 'فقدت مفتاح استعادة البيانات؟',
        redisplay: {
          verification_unavailable:
            'لا يمكن عرض المفتاح مرة أخرى في هذا الإصدار لأن التحقق الموثوق من المستخدم عبر نظام التشغيل غير متاح، وقد أُجّل إلى إصدار لاحق. ما زالت قاعدة البيانات تعمل على هذا الجهاز. احتفظ بالجهاز وبيانات دكانة وحساب النظام كما هي، وابحث عن المفتاح المحفوظ. بدون المفتاح قد يتعذر استعادة البيانات إذا تعطل هذا الجهاز.',
          failed: 'تعذر إكمال الطلب ولم يُعرض المفتاح. أعد المحاولة، وإذا تكرر الخطأ فأعد تشغيل دكانة.',
        },
        errors: {
          storage_unavailable: 'تحقق من الوصول إلى مجلد بيانات التطبيق.',
          already_owned: 'قاعدة البيانات مستخدمة في نسخة أخرى من دكانة. أغلقها ثم أعد المحاولة.',
          key_missing: 'مفتاح الجهاز مفقود. يلزم استعادة البيانات.',
          key_denied: 'تعذر الوصول إلى المفتاح. تحقق من صلاحيات حساب النظام.',
          key_unavailable: 'مخزن مفاتيح النظام غير متاح.',
          key_invalid: 'مفتاح الجهاز غير صالح. يلزم الاستعادة.',
          database_missing: 'ملف قاعدة البيانات مفقود. يلزم الاستعادة.',
          database_invalid: 'تعذر فتح قاعدة البيانات المحمية. تحقق من المفتاح والملف أو استعد نسخة احتياطية.',
          encryption_unavailable: 'محرك التشفير غير متاح. تحقق من تثبيت التطبيق.',
          schema_unsupported:
            'إصدار بنية البيانات غير مدعوم. لم يتم تعديل قاعدة البيانات أو تخفيض إصدارها. تحقق من إصدار دكانة أو استعد نسخة احتياطية متوافقة.',
          migration_failed:
            'توقف تحديث بنية البيانات وأُوقف الوصول العادي. بقيت البيانات السابقة ونسخة الأمان سليمة؛ يلزم التحقق أو الاستعادة.',
          operation_failed: 'تعذر إكمال العملية. أعد التحقق.',
          recovery_helper_unavailable:
            'أداة إنشاء مفتاح الاستعادة المعتمدة غير متاحة. تحقق من تثبيت دكانة ثم أعد المحاولة.',
          backup_target_unavailable: 'وجهة النسخ الاحتياطي غير متاحة أو لا يمكن الكتابة فيها.',
          backup_target_full: 'المساحة غير كافية على وجهة النسخ الاحتياطي.',
          backup_too_large: 'حجم قاعدة البيانات يتجاوز الحد المسموح به للنسخ الاحتياطي.',
          backup_verification_failed: 'مفتاح الاستعادة غير صحيح أو ملف النسخة تالف أو غير مكتمل أو غير مدعوم.',
          backup_in_progress: 'توجد عملية نسخ احتياطي أخرى قيد التنفيذ حالياً.',
          restore_safety_backup_failed: 'فشل إنشاء نسخة الأمان الاحتياطية. لم يتم استبدال البيانات.',
          restore_safety_backup_full:
            'المساحة غير كافية لإنشاء نسخة الأمان الاحتياطية. تم الحفاظ على البيانات الحالية.',
          restore_safety_backup_unavailable: 'وجهة نسخة الأمان الاحتياطية غير متاحة. تم الحفاظ على البيانات الحالية.',
          restore_confirmation_required: 'يجب تأكيد استبدال البيانات الحالية.',
          restore_preservation_failed: 'تعذر حفظ نسخة من الملفات الحالية. لم يتم استبدال أي شيء.',
          restore_preservation_full: 'المساحة غير كافية لحفظ الملفات الحالية. لم يتم استبدال أي شيء.',
          restore_preservation_unavailable:
            'مجلد حفظ الملفات الحالية غير متاح أو لا يمكن الكتابة فيه. لم يتم استبدال أي شيء.',
        },
      },
      backup: {
        title: 'النسخ الاحتياطي اليدوي والتلقائي المشفر',
        description:
          'أنشئ نسخة احتياطية مشفرة وقابلة للنقل مع التحقق الكامل قبل اعتمادها. النسخ اليدوية ونسخ الأمان لا تُحذف تلقائياً.',
        automatic: {
          title: 'النسخ الاحتياطي التلقائي اليومي',
          scheduleLabel: 'الجدول اليومي',
          completedToday: 'مكتملة لليوم',
          due: 'مستحقة للتشغيل',
          lastSuccessLabel: 'آخر نسخة تلقائية ناجحة',
          retentionLabel: 'النسخ التلقائية المحفوظة',
          retentionValue: '{{retained}} / {{limit}}',
          targetLabel: 'وجهة النسخ التلقائي',
          targetUnavailable:
            'وجهة النسخ التلقائي غير متاحة أو غير قابلة للكتابة. لن تُحذف النسخ السابقة ولن يتم استخدام وجهة بديلة.',
          saveTarget: 'اعتماد الوجهة للنسخ التلقائي',
          resetTarget: 'إرجاع الوجهة الافتراضية للتلقائي',
          targetSaved: 'تم تحديث وجهة النسخ الاحتياطي التلقائي.',
          runNow: 'فحص النسخ التلقائي الآن',
          lastAttemptFailed: 'فشلت آخر محاولة تلقائية. بقيت النسخ السابقة سليمة.',
        },
        lastSuccessLabel: 'آخر نسخة ناجحة',
        lastAttemptLabel: 'آخر محاولة',
        never: 'لا توجد بعد',
        outcome: {
          success: 'نجحت',
          failure: 'فشلت',
        },
        targetLabel: 'مجلد الوجهة (اختياري)',
        targetPlaceholder: 'المسار الافتراضي المحلي',
        activeTarget: 'الوجهة الحالية',
        pickerNote: 'أدخل مسار مجلد مطلق لقرص أو مجلد منفصل. منتقي المجلدات الأصلي بانتظار اعتماد التبعية.',
        sameDiskWarning:
          'تحذير: هذه الوجهة على نفس القرص الذي يحتوي قاعدة البيانات وقد يُفقد الاثنان معاً عند تلف القرص.',
        createManual: 'إنشاء نسخة احتياطية يدوية',
        working: 'جارٍ إنشاء النسخة والتحقق منها…',
        checkTarget: 'فحص الوجهة',
        useDefault: 'استخدام الوجهة الافتراضية',
        createdSummary: 'تم إنشاء النسخة الاحتياطية والتحقق منها ({{size}} بايت):',
        stages: {
          snapshotting: 'جارٍ أخذ لقطة متسقة من قاعدة البيانات…',
          encrypting: 'جارٍ تشفير النسخة الاحتياطية…',
          writing: 'جارٍ كتابة الملف المشفر في الوجهة…',
          verifying: 'جارٍ التحقق الكامل من النسخة الاحتياطية…',
          complete: 'اكتملت النسخة الاحتياطية وتم التحقق منها بنجاح.',
          failed: 'فشل إنشاء النسخة الاحتياطية. بقيت بياناتك والنسخ السابقة سليمة.',
        },
        errors: {
          backup_target_unavailable: 'وجهة النسخ الاحتياطي غير موجودة أو غير قابلة للكتابة. لم يتم استخدام وجهة بديلة.',
          backup_target_full: 'لا توجد مساحة كافية على وجهة النسخ الاحتياطي. لم تتغير بياناتك أو النسخ السابقة.',
          backup_too_large: 'حجم قاعدة البيانات يتجاوز الحد المسموح به حالياً.',
          backup_verification_failed: 'فشل التحقق من النسخة الاحتياطية وتم حذف الملف المؤقت.',
          backup_in_progress: 'توجد عملية نسخ احتياطي أخرى قيد التنفيذ. انتظر اكتمالها ثم أعد المحاولة.',
          recovery_helper_unavailable: 'أداة التشفير المعتمدة غير متاحة. تحقق من تثبيت دكانة.',
          storage_unavailable: 'تعذر الوصول إلى التخزين المحلي.',
          database_invalid: 'تعذر قراءة بيانات قاعدة البيانات المحمية.',
          operation_failed: 'تعذر إكمال عملية النسخ الاحتياطي. أعد المحاولة.',
        },
      },
      meta: {
        directionLabel: 'الاتجاه',
        directionValue: 'من اليمين إلى اليسار (RTL)',
        fontLabel: 'الخط',
        fontValue: 'Cairo (مضمّن محلياً)',
        digitsLabel: 'الأرقام',
        versionLabel: 'الإصدار',
        motionLabel: 'الحركة',
        motionActive: 'مفعّلة',
        motionReduced: 'مخفّضة وفق إعداد النظام',
      },
    },
  },
  en: {
    translation: {
      appName: 'Dukkana',
      nav: {
        label: 'Primary navigation',
        home: 'Home',
        status: 'Shell Status',
      },
      language: {
        label: 'Language',
        ar: 'العربية',
        en: 'English',
      },
      home: {
        title: 'Foundation Shell',
        description: 'Empty Arabic and English desktop shell that works completely offline.',
      },
      status: {
        title: 'Runtime Details',
        description: 'Current direction, font, and digit settings.',
      },
      server: {
        label: 'Local server',
        loading: 'Checking server status…',
        running: 'Running on this device only',
        unavailable: 'Local server unavailable. Restart Dukkana to check again.',
      },
      database: {
        label: 'Protected local database',
        pending: 'Working…',
        hideKey: 'Hide key',
        loading: 'Checking database…',
        setup_required: 'Database setup is required.',
        confirmation_required: 'Save your Data Recovery Key before continuing.',
        ready: 'Database is ready and encrypted.',
        recovery_required: 'Database requires recovery or attention.',
        initialize: 'Set up a new database',
        restore: {
          title: 'Restore Backup',
          warning:
            'Restore replaces all current data. Later records will leave the active database and remain only in the prior Safety Backup.',
          archive: 'Backup file path',
          key: 'Recovery Key',
          target: 'Safety Backup folder (optional)',
          confirm: 'I confirm full replacement of the current data.',
          pending: 'Verifying and restoring. Please wait.',
          cancel: 'Cancel',
          exceptionalWarning:
            'The current data cannot be read, so no verified Safety Backup can be made. The files will be copied as they are into a preserved-unreadable folder before replacement. This raw copy is not a verified Safety Backup and the data in it may be unrecoverable.',
          preservationTarget: 'Folder to preserve the current files in (optional)',
          exceptionalConfirm:
            'I understand the preserved files may be unrecoverable and confirm replacing the current data.',
        },
        showKey: 'Show setup recovery key',
        saved: 'I saved my Data Recovery Key securely outside this device.',
        confirm: 'Confirm saved key',
        schema: 'Schema version',
        retry: 'Check again',
        recoveryGuidance:
          'The database was not reinitialized and partial access is blocked. Check again after resolving the issue. Where Restore is offered, you can restore a Safety or manual Backup.',
        diagnosticCode: 'Diagnostic code:',
        lossRisk:
          'Keep the key securely outside this device. Losing both device key access and the Data Recovery Key may make recovery impossible.',
        trust:
          'Encryption protects stored data. It does not protect against a compromised running operating system, other people using the same OS account, or network attacks. The OS account is the trust boundary for now; Dukkana does not verify the shop owner until a later version.',
        auditTrust:
          'The application only adds to the Audit Log; it never edits or deletes entries. However, anyone with access to the database file and its key can change the log outside the application.',
        oldBackups:
          'Each Backup remains recoverable with its own Data Recovery Key, so keep older keys. Key rotation and revocation are not available in this version.',
        lostKey: 'Lost your Data Recovery Key?',
        redisplay: {
          verification_unavailable:
            'This version cannot show the key again because trustworthy operating system user verification is not available; it is deferred to a later version. The database still works on this device. Keep this device, its Dukkana data and the OS account intact, and look for your saved key. Without the key, recovery may be impossible if this device fails.',
          failed:
            'The request could not be completed and the key was not shown. Try again; if it keeps failing, restart Dukkana.',
        },
        errors: {
          storage_unavailable: 'Check access to the application data directory.',
          already_owned: 'Another Dukkana instance owns the database. Close it and retry.',
          key_missing: 'The device key is missing. Recovery is required.',
          key_denied: 'Device key access was denied. Check OS account permissions.',
          key_unavailable: 'The OS key store is unavailable.',
          key_invalid: 'The device key is invalid. Recovery is required.',
          database_missing: 'The database file is missing. Recovery is required.',
          database_invalid: 'Cannot open the protected database. Check the key and file or recover from a backup.',
          encryption_unavailable: 'Encryption engine unavailable. Check the application installation.',
          schema_unsupported:
            'Unsupported database schema. The database was not modified or downgraded. Check the Dukkana version or restore a compatible Backup.',
          migration_failed:
            'Schema migration stopped and normal access is paused. Previous data and the Safety Backup were preserved; verification or recovery is required.',
          operation_failed: 'The operation failed. Check again.',
          recovery_helper_unavailable:
            'The verified recovery-key helper is unavailable. Check the Dukkana installation and retry.',
          backup_target_unavailable: 'The backup destination is unavailable or not writable.',
          backup_target_full: 'There is not enough free space at the backup destination.',
          backup_too_large: 'The database exceeds the supported backup size limit.',
          backup_verification_failed:
            'The Recovery Key is incorrect or the Backup file is corrupt, incomplete, or unsupported.',
          backup_in_progress: 'Another backup operation is already in progress.',
          restore_safety_backup_failed: 'Safety Backup failed. Current data was preserved.',
          restore_safety_backup_full: 'There is insufficient space for the Safety Backup. Current data was preserved.',
          restore_safety_backup_unavailable:
            'The Safety Backup destination is unavailable. Current data was preserved.',
          restore_confirmation_required: 'Confirm replacement of the current data.',
          restore_preservation_failed: 'The current files could not be preserved. Nothing was replaced.',
          restore_preservation_full: 'There is insufficient space to preserve the current files. Nothing was replaced.',
          restore_preservation_unavailable:
            'The folder for preserving the current files is unavailable or not writable. Nothing was replaced.',
        },
      },
      backup: {
        title: 'Manual and automatic encrypted Backups',
        description:
          'Create a portable encrypted Backup that is fully verified before success. Manual and Safety Backups are excluded from automatic pruning.',
        automatic: {
          title: 'Daily automatic Backup',
          scheduleLabel: 'Daily schedule',
          completedToday: 'Completed today',
          due: 'Due now',
          lastSuccessLabel: 'Last automatic Backup',
          retentionLabel: 'Retained automatic copies',
          retentionValue: '{{retained}} / {{limit}}',
          targetLabel: 'Automatic destination',
          targetUnavailable:
            'The automatic backup destination is missing or not writable. Previous Backups were preserved and no fallback was used.',
          saveTarget: 'Use for automatic Backups',
          resetTarget: 'Reset automatic destination',
          targetSaved: 'Automatic Backup destination updated.',
          runNow: 'Check automatic Backup now',
          lastAttemptFailed: 'The last automatic Backup attempt failed. Previous Backups were preserved.',
        },
        lastSuccessLabel: 'Last successful Backup',
        lastAttemptLabel: 'Last attempt',
        never: 'None yet',
        outcome: {
          success: 'Succeeded',
          failure: 'Failed',
        },
        targetLabel: 'Destination folder (optional)',
        targetPlaceholder: 'Default local folder',
        activeTarget: 'Active destination',
        pickerNote:
          'Enter an absolute folder path for a separate disk or folder. Native folder picker awaits dependency approval.',
        sameDiskWarning:
          'Warning: this destination is on the same disk as the active database; both may be lost together if the disk fails.',
        createManual: 'Create manual Backup',
        working: 'Creating and verifying Backup…',
        checkTarget: 'Check destination',
        useDefault: 'Use default destination',
        createdSummary: 'Backup created and verified ({{size}} bytes):',
        stages: {
          snapshotting: 'Taking a consistent database snapshot…',
          encrypting: 'Encrypting Backup container…',
          writing: 'Writing encrypted Backup file…',
          verifying: 'Verifying completed Backup…',
          complete: 'Backup completed and verified.',
          failed: 'Backup failed. Your data and previous Backups were preserved.',
        },
        errors: {
          backup_target_unavailable:
            'The backup destination is missing or not writable. No fallback destination was used.',
          backup_target_full:
            'There is not enough free space at the backup destination. Your data and previous Backups were preserved.',
          backup_too_large: 'The database exceeds the current backup size limit.',
          backup_verification_failed: 'Backup verification failed and the temporary file was removed.',
          backup_in_progress: 'Another Backup operation is already in progress. Wait for it to finish and retry.',
          recovery_helper_unavailable: 'The verified encryption helper is unavailable. Check the Dukkana installation.',
          storage_unavailable: 'Local storage is unavailable.',
          database_invalid: 'Could not read protected database metadata.',
          operation_failed: 'The Backup operation failed. Try again.',
        },
      },
      meta: {
        directionLabel: 'Direction',
        directionValue: 'Left-to-right (LTR)',
        fontLabel: 'Font',
        fontValue: 'Cairo (bundled locally)',
        digitsLabel: 'Digits',
        versionLabel: 'Version',
        motionLabel: 'Motion',
        motionActive: 'Enabled',
        motionReduced: 'Reduced by system preference',
      },
    },
  },
} as const;

void i18n.use(initReactI18next).init({
  resources,
  lng: 'ar',
  fallbackLng: 'ar',
  interpolation: { escapeValue: false },
});

export function applyDocumentLocale(locale: AppLocale): void {
  if (typeof document === 'undefined') return;
  const dir = getDirection(locale);
  document.documentElement.lang = locale;
  document.documentElement.dir = dir;
}

export default i18n;
