#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct X509CertificateCollection {
    __cordl_parent: crate::System::Collections::CollectionBase,
}
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Security.Cryptography.X509Certificates";
    const CLASS_NAME: &'static str = "X509CertificateCollection";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Security.Cryptography.X509Certificates",
                "X509CertificateCollection",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Security.Cryptography.X509Certificates", "X509CertificateCollection"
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
#[cfg(feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection")]
impl std::ops::Deref
    for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection
{
    type Target = crate::System::Collections::CollectionBase;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection")]
impl std::ops::DerefMut
    for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection")]
impl crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection {
    #[cfg(
        feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
    )]
    pub type X509CertificateEnumerator = crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator;
    pub fn AddRange(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("AddRange")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "AddRange", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetEnumerator(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator,
        >,
    >{
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator,
                            >,
                            0usize,
                        >("GetEnumerator")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetEnumerator", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn GetHashCode(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 2u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    2u16, "GetHashCode"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New_0() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn New_X509CertificateCollection1(
        value: quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
                            >),
                            (),
                            (),
                            1usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}", <
                                Self as quest_hook::libil2cpp::Type > ::class()
                            )
                        })
                })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (value))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor_0(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_X509CertificateCollection1(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn get_Item(
        &mut self,
        index: i32,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509Certificate,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (i32),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Security::Cryptography::X509Certificates::X509Certificate,
                            >,
                            1usize,
                        >("get_Item")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_Item", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509Certificate,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (index))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct X509CertificateCollection_X509CertificateEnumerator {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub enumerator: quest_hook::libil2cpp::Gc<crate::System::Collections::IEnumerator>,
}
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Security.Cryptography.X509Certificates";
    const CLASS_NAME: &'static str = "X509CertificateCollection/X509CertificateEnumerator";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "System.Security.Cryptography.X509Certificates",
                        "X509CertificateCollection/X509CertificateEnumerator",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found",
                            "System.Security.Cryptography.X509Certificates",
                            "X509CertificateCollection/X509CertificateEnumerator"
                        )
                    })
            })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class().is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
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
#[cfg(
    feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
impl std::ops::Deref
for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
impl std::ops::DerefMut
for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
impl crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator {
    pub fn MoveNext(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), bool, 0usize>("MoveNext")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "MoveNext", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        mappings: quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self = <Self as quest_hook::libil2cpp::Type>::class()
            .instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
                            >),
                            (),
                            (),
                            1usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}", <
                                Self as quest_hook::libil2cpp::Type > ::class()
                            )
                        })
                })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (mappings))?
        };
        Ok(__cordl_object.into())
    }
    pub fn System_Collections_IEnumerator_MoveNext(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            bool,
                            0usize,
                        >("System.Collections.IEnumerator.MoveNext")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "System.Collections.IEnumerator.MoveNext", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn System_Collections_IEnumerator_Reset(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Void,
                            0usize,
                        >("System.Collections.IEnumerator.Reset")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "System.Collections.IEnumerator.Reset", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, ())?
        };
        Ok(__cordl_ret.into())
    }
    pub fn System_Collections_IEnumerator_get_Current(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            0usize,
                        >("System.Collections.IEnumerator.get_Current")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "System.Collections.IEnumerator.get_Current", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppObject,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        mappings: quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (mappings))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_Current(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509Certificate,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Security::Cryptography::X509Certificates::X509Certificate,
                            >,
                            0usize,
                        >("get_Current")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_Current", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Security::Cryptography::X509Certificates::X509Certificate,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
impl AsRef<crate::System::Collections::IEnumerator>
for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator {
    fn as_ref(&self) -> &crate::System::Collections::IEnumerator {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(
    feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
impl AsMut<crate::System::Collections::IEnumerator>
for crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator {
    fn as_mut(&mut self) -> &mut crate::System::Collections::IEnumerator {
        unsafe { std::mem::transmute(self) }
    }
}
