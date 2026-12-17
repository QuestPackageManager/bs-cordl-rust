#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyAlgorithmTag")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum PublicKeyAlgorithmTag {
    #[cfg_attr(feature = "derive_Default", default)]
    DiffieHellman = 21i32,
    Dsa = 17i32,
    EC = 18i32,
    ECDsa = 19i32,
    EdDsa = 22i32,
    ElGamalEncrypt = 16i32,
    ElGamalGeneral = 20i32,
    Experimental_1 = 100i32,
    Experimental_10 = 109i32,
    Experimental_11 = 110i32,
    Experimental_2 = 101i32,
    Experimental_3 = 102i32,
    Experimental_4 = 103i32,
    Experimental_5 = 104i32,
    Experimental_6 = 105i32,
    Experimental_7 = 106i32,
    Experimental_8 = 107i32,
    Experimental_9 = 108i32,
    RsaEncrypt = 2i32,
    RsaGeneral = 1i32,
    RsaSign = 3i32,
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyAlgorithmTag")]
unsafe impl quest_hook::libil2cpp::Type for crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "Org.BouncyCastle.Bcpg";
    const CLASS_NAME: &'static str = "PublicKeyAlgorithmTag";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Org.BouncyCastle.Bcpg",
                "PublicKeyAlgorithmTag",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Org.BouncyCastle.Bcpg", "PublicKeyAlgorithmTag"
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
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyAlgorithmTag")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag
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
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyAlgorithmTag")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag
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
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyAlgorithmTag")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag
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
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+PublicKeyAlgorithmTag")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag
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
