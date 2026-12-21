use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CultureInfo")]
cordl_type! {
    #[il2cpp("System.Globalization", "CultureInfo", feature = "System+Globalization+CultureInfo")]
    class CultureInfo: __il::Il2CppObject {
        implements {
            crate::System::ICloneable,
            crate::System::IFormatProvider,
        }
        fields {
            pub m_isReadOnly: bool,
            pub cultureID: i32,
            pub parent_lcid: i32,
            pub datetime_index: i32,
            pub number_index: i32,
            pub default_calendar_type: i32,
            pub m_useUserOverride: bool,
            pub numInfo: __il::Gc<crate::System::Globalization::NumberFormatInfo>,
            pub dateTimeInfo: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>,
            pub textInfo: __il::Gc<crate::System::Globalization::TextInfo>,
            pub m_name: __il::Gc<__il::Il2CppString>,
            pub englishname: __il::Gc<__il::Il2CppString>,
            pub nativename: __il::Gc<__il::Il2CppString>,
            pub iso3lang: __il::Gc<__il::Il2CppString>,
            pub iso2lang: __il::Gc<__il::Il2CppString>,
            pub win3lang: __il::Gc<__il::Il2CppString>,
            pub territory: __il::Gc<__il::Il2CppString>,
            pub native_calendar_names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub compareInfo: __il::Gc<crate::System::Globalization::CompareInfo>,
            pub textinfo_data: __il::Gc<__il::Il2CppObject>,
            pub m_dataItem: i32,
            pub calendar: __il::Gc<crate::System::Globalization::Calendar>,
            pub parent_culture: __il::Gc<crate::System::Globalization::CultureInfo>,
            pub constructed: bool,
            pub cached_serialized_form: __il::Gc<__il::Il2CppArray<u8>>,
            pub m_cultureData: __il::Gc<crate::System::Globalization::CultureData>,
            pub m_isInherited: bool,
        }
        consts {
            CalendarTypeBits: i32 = 8i32;
            InvariantCultureId: i32 = 127i32;
            LOCALE_INVARIANT: i32 = 127i32;
            MSG_READONLY: &'static str = "This instance is read only";
        }
        types {
            #[cfg(feature = "System+Globalization+CultureInfo+Data")]
            pub Data = crate::System::Globalization::CultureInfo_Data;
            #[cfg(feature = "System+Globalization+CultureInfo+OnCultureInfoChangedDelegate")]
            pub OnCultureInfoChangedDelegate = crate::System::Globalization::CultureInfo_OnCultureInfoChangedDelegate;
        }
        methods {
            inst fn CheckNeutral();
            virtual(11) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn Construct();
            static fn ConstructCurrentCulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn ConstructCurrentUICulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn ConstructInvariant(read_only: bool);
            inst fn ConstructLocaleFromName(name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CreateCalendar(calendarType: i32) -> __il::Gc<crate::System::Globalization::Calendar>;
            static fn CreateCulture(name: __il::Gc<__il::Il2CppString>, reference: bool) -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn CreateNotFoundException(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn CreateSpecificCulture(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn CreateSpecificCultureFromNeutral(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn CreateTextInfo(readOnly: bool) -> __il::Gc<crate::System::Globalization::TextInfo>;
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetCultureInfoForUserPreferredLanguageInAppX() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn GetCultureInfo_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Globalization::CultureInfo> = "GetCultureInfo";
            static fn GetCultureInfo_i32_0(culture: i32) -> __il::Gc<crate::System::Globalization::CultureInfo> = "GetCultureInfo";
            static fn GetCultures(types: crate::System::Globalization::CultureTypes) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::CultureInfo>>>;
            virtual(19) fn GetFormat(formatType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetTextInfoData() -> crate::System::Globalization::CultureInfo_Data;
            static fn InitializeUserPreferredCultureInfoInAppX(onCultureInfoChangedInAppX: __il::Gc<crate::System::Globalization::CultureInfo_OnCultureInfoChangedDelegate>);
            ctor fn New_6();
            ctor fn New_Il2CppString3(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString__cordl_bool4(name: __il::Gc<__il::Il2CppString>, useUserOverride: bool);
            ctor fn New_Il2CppString__cordl_bool__cordl_bool5(name: __il::Gc<__il::Il2CppString>, useUserOverride: bool, read_only: bool);
            ctor fn New_i32_0(culture: i32);
            ctor fn New_i32__cordl_bool1(culture: i32, useUserOverride: bool);
            ctor fn New_i32__cordl_bool__cordl_bool2(culture: i32, useUserOverride: bool, read_only: bool);
            static fn OnCultureInfoChangedInAppX(language: __il::Gc<__il::Il2CppString>);
            static fn SetCultureInfoForUserPreferredLanguageInAppX(cultureInfo: __il::Gc<crate::System::Globalization::CultureInfo>);
            static fn SetUserPreferredCultureInfoInAppX(name: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn VerifyCultureName_CultureInfo1(culture: __il::Gc<crate::System::Globalization::CultureInfo>, throwException: bool) -> bool = "VerifyCultureName";
            static fn VerifyCultureName_Il2CppString0(cultureName: __il::Gc<__il::Il2CppString>, throwException: bool) -> bool = "VerifyCultureName";
            inst fn _ctor_6() = ".ctor";
            inst fn _ctor_Il2CppString3(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool4(name: __il::Gc<__il::Il2CppString>, useUserOverride: bool) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool__cordl_bool5(name: __il::Gc<__il::Il2CppString>, useUserOverride: bool, read_only: bool) = ".ctor";
            inst fn _ctor_i32_0(culture: i32) = ".ctor";
            inst fn _ctor_i32__cordl_bool1(culture: i32, useUserOverride: bool) = ".ctor";
            inst fn _ctor_i32__cordl_bool__cordl_bool2(culture: i32, useUserOverride: bool, read_only: bool) = ".ctor";
            inst fn construct_internal_locale_from_lcid(lcid: i32) -> bool;
            inst fn construct_internal_locale_from_name(name: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(8) fn get_Calendar() -> __il::Gc<crate::System::Globalization::Calendar>;
            inst fn get_CalendarType() -> i32;
            virtual(12) fn get_CompareInfo() -> __il::Gc<crate::System::Globalization::CompareInfo>;
            static fn get_CurrentCulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn get_CurrentUICulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            virtual(16) fn get_DateTimeFormat() -> __il::Gc<crate::System::Globalization::DateTimeFormatInfo>;
            static fn get_DefaultThreadCurrentCulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn get_DefaultThreadCurrentUICulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            virtual(18) fn get_EnglishName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HasInvariantCultureName() -> bool;
            static fn get_InvariantCulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            virtual(13) fn get_IsNeutralCulture() -> bool;
            virtual(6) fn get_LCID() -> i32;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_NumberFormat() -> __il::Gc<crate::System::Globalization::NumberFormatInfo>;
            virtual(9) fn get_Parent() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get_SortName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Territory() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_TextInfo() -> __il::Gc<crate::System::Globalization::TextInfo>;
            static fn get_UserDefaultCulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            static fn get_UserDefaultUICulture() -> __il::Gc<crate::System::Globalization::CultureInfo>;
            inst fn get__cultureData() -> __il::Gc<crate::System::Globalization::CultureData>;
            inst fn get__isInherited() -> bool;
            inst fn get__name() -> __il::Gc<__il::Il2CppString>;
            static fn get_current_locale_name() -> __il::Gc<__il::Il2CppString>;
            static fn insert_into_shared_tables(c: __il::Gc<crate::System::Globalization::CultureInfo>);
            static fn internal_get_cultures(neutral: bool, specific: bool, installed: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Globalization::CultureInfo>>>;
            static fn set_CurrentCulture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            static fn set_CurrentUICulture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            virtual(17) fn set_DateTimeFormat(value: __il::Gc<crate::System::Globalization::DateTimeFormatInfo>);
            static fn set_DefaultThreadCurrentCulture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            static fn set_DefaultThreadCurrentUICulture(value: __il::Gc<crate::System::Globalization::CultureInfo>);
            virtual(15) fn set_NumberFormat(value: __il::Gc<crate::System::Globalization::NumberFormatInfo>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+CultureInfo+Data")]
cordl_type! {
    #[il2cpp("System.Globalization", "CultureInfo/Data", feature = "System+Globalization+CultureInfo+Data")]
    struct CultureInfo_Data {
        fields {
            pub ansi: i32,
            pub ebcdic: i32,
            pub mac: i32,
            pub oem: i32,
            pub right_to_left: bool,
            pub list_sep: u8,
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+CultureInfo+OnCultureInfoChangedDelegate")]
cordl_type! {
    #[il2cpp("System.Globalization", "CultureInfo/OnCultureInfoChangedDelegate", feature = "System+Globalization+CultureInfo+OnCultureInfoChangedDelegate")]
    class CultureInfo_OnCultureInfoChangedDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(language: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
