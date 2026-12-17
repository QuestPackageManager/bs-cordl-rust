#[cfg(feature = "cordl_class_System+Globalization+CalendarId")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(u16)]
pub enum CalendarId {
    #[cfg_attr(feature = "derive_Default", default)]
    CHINESELUNISOLAR = 15u16,
    GREGORIAN = 1u16,
    GREGORIAN_ARABIC = 10u16,
    GREGORIAN_ME_FRENCH = 9u16,
    GREGORIAN_US = 2u16,
    GREGORIAN_XLIT_ENGLISH = 11u16,
    GREGORIAN_XLIT_FRENCH = 12u16,
    HEBREW = 8u16,
    HIJRI = 6u16,
    JAPAN = 3u16,
    JAPANESELUNISOLAR = 14u16,
    JULIAN = 13u16,
    KOREA = 5u16,
    KOREANLUNISOLAR = 20u16,
    LAST_CALENDAR = 23u16,
    LUNAR_ETO_CHN = 17u16,
    LUNAR_ETO_KOR = 18u16,
    LUNAR_ETO_ROKUYOU = 19u16,
    PERSIAN = 22u16,
    SAKA = 16u16,
    TAIWAN = 4u16,
    TAIWANLUNISOLAR = 21u16,
    THAI = 7u16,
    UNINITIALIZED_VALUE = 0u16,
}
#[cfg(feature = "cordl_class_System+Globalization+CalendarId")]
unsafe impl quest_hook::libil2cpp::Type for crate::System::Globalization::CalendarId {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "System.Globalization";
    const CLASS_NAME: &'static str = "CalendarId";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("System.Globalization", "CalendarId")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "System.Globalization", "CalendarId"
                    )
                })
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_System+Globalization+CalendarId")]
unsafe impl quest_hook::libil2cpp::Argument for crate::System::Globalization::CalendarId {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_System+Globalization+CalendarId")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::System::Globalization::CalendarId {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_System+Globalization+CalendarId")]
unsafe impl quest_hook::libil2cpp::Returned for crate::System::Globalization::CalendarId {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_System+Globalization+CalendarId")]
unsafe impl quest_hook::libil2cpp::Return for crate::System::Globalization::CalendarId {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
