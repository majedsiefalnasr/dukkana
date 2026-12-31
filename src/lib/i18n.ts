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
