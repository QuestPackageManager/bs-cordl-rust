#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509VerificationFlags")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum X509VerificationFlags {
    #[cfg_attr(feature = "derive_Default", default)]
    AllFlags = 4095i32,
    AllowUnknownCertificateAuthority = 16i32,
    IgnoreCertificateAuthorityRevocationUnknown = 1024i32,
    IgnoreCtlNotTimeValid = 2i32,
    IgnoreCtlSignerRevocationUnknown = 512i32,
    IgnoreEndRevocationUnknown = 256i32,
    IgnoreInvalidBasicConstraints = 8i32,
    IgnoreInvalidName = 64i32,
    IgnoreInvalidPolicy = 128i32,
    IgnoreNotTimeNested = 4i32,
    IgnoreNotTimeValid = 1i32,
    IgnoreRootRevocationUnknown = 2048i32,
    IgnoreWrongUsage = 32i32,
    NoFlag = 0i32,
}
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509VerificationFlags")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Security::Cryptography::X509Certificates::X509VerificationFlags
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "System.Security.Cryptography.X509Certificates";
    const CLASS_NAME: &'static str = "X509VerificationFlags";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Security.Cryptography.X509Certificates",
                "X509VerificationFlags",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Security.Cryptography.X509Certificates", "X509VerificationFlags"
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
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509VerificationFlags")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::System::Security::Cryptography::X509Certificates::X509VerificationFlags
{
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
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509VerificationFlags")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::System::Security::Cryptography::X509Certificates::X509VerificationFlags
{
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
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509VerificationFlags")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::System::Security::Cryptography::X509Certificates::X509VerificationFlags
{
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
#[cfg(feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509VerificationFlags")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::System::Security::Cryptography::X509Certificates::X509VerificationFlags
{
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
