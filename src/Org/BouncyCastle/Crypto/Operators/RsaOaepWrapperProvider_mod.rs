#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct RsaOaepWrapperProvider {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub digestOid: quest_hook::libil2cpp::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::Org::BouncyCastle::Crypto::Operators::RsaOaepWrapperProvider
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Org.BouncyCastle.Crypto.Operators";
    const CLASS_NAME: &'static str = "RsaOaepWrapperProvider";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Org.BouncyCastle.Crypto.Operators",
                "RsaOaepWrapperProvider",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Org.BouncyCastle.Crypto.Operators", "RsaOaepWrapperProvider"
                )
            })
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
impl std::ops::Deref for crate::Org::BouncyCastle::Crypto::Operators::RsaOaepWrapperProvider {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
impl std::ops::DerefMut for crate::Org::BouncyCastle::Crypto::Operators::RsaOaepWrapperProvider {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
impl crate::Org::BouncyCastle::Crypto::Operators::RsaOaepWrapperProvider {
    pub fn New(
        digestOid: quest_hook::libil2cpp::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::Org::BouncyCastle::Asn1::DerObjectIdentifier,
                        >), (), (), 1usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class()
                            )
                        })
                })
            };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (digestOid))? };
        Ok(__cordl_object.into())
    }
    pub fn Org_BouncyCastle_Crypto_Operators_WrapperProvider_CreateWrapper(
        &mut self,
        forWrapping: bool,
        parameters: quest_hook::libil2cpp::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                bool,
                                quest_hook::libil2cpp::Gc<
                                    crate::Org::BouncyCastle::Crypto::ICipherParameters,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            2usize,
                        >(
                            "Org.BouncyCastle.Crypto.Operators.WrapperProvider.CreateWrapper",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Org.BouncyCastle.Crypto.Operators.WrapperProvider.CreateWrapper",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked(self, (forWrapping, parameters))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        digestOid: quest_hook::libil2cpp::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::Org::BouncyCastle::Asn1::DerObjectIdentifier,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (digestOid))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Org::BouncyCastle::Crypto::Operators::RsaOaepWrapperProvider
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Org::BouncyCastle::Crypto::Operators::RsaOaepWrapperProvider
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
impl AsRef<crate::Org::BouncyCastle::Crypto::Operators::WrapperProvider>
    for crate::Org::BouncyCastle::Crypto::Operators::RsaOaepWrapperProvider
{
    fn as_ref(&self) -> &crate::Org::BouncyCastle::Crypto::Operators::WrapperProvider {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "Org+BouncyCastle+Crypto+Operators+RsaOaepWrapperProvider")]
impl AsMut<crate::Org::BouncyCastle::Crypto::Operators::WrapperProvider>
    for crate::Org::BouncyCastle::Crypto::Operators::RsaOaepWrapperProvider
{
    fn as_mut(&mut self) -> &mut crate::Org::BouncyCastle::Crypto::Operators::WrapperProvider {
        unsafe { std::mem::transmute(self) }
    }
}
