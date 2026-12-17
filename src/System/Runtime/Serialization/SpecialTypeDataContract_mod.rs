#[cfg(feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct SpecialTypeDataContract {
    __cordl_parent: crate::System::Runtime::Serialization::DataContract,
    pub helper: quest_hook::libil2cpp::Gc<
        crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper,
    >,
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Runtime::Serialization::SpecialTypeDataContract
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Runtime.Serialization";
    const CLASS_NAME: &'static str = "SpecialTypeDataContract";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Runtime.Serialization",
                "SpecialTypeDataContract",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Runtime.Serialization", "SpecialTypeDataContract"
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
#[cfg(feature = "System+Runtime+Serialization+SpecialTypeDataContract")]
impl std::ops::Deref for crate::System::Runtime::Serialization::SpecialTypeDataContract {
    type Target = crate::System::Runtime::Serialization::DataContract;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Runtime+Serialization+SpecialTypeDataContract")]
impl std::ops::DerefMut for crate::System::Runtime::Serialization::SpecialTypeDataContract {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Runtime+Serialization+SpecialTypeDataContract")]
impl crate::System::Runtime::Serialization::SpecialTypeDataContract {
    #[cfg(
        feature = "System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
    )]
    pub type SpecialTypeDataContractCriticalHelper = crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper;
    pub fn New(
        _cordl_type: quest_hook::libil2cpp::Gc<crate::System::Type>,
        name: quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
        ns: quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<crate::System::Type>,
                        quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
                        quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
                    ), (), (), 3usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (_cordl_type, name, ns))?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        _cordl_type: quest_hook::libil2cpp::Gc<crate::System::Type>,
        name: quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
        ns: quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::System::Type>,
                            quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
                            quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (_cordl_type, name, ns))? };
        Ok(__cordl_ret.into())
    }
    pub fn get_IsBuiltInDataContract(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 4u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    4u16, "get_IsBuiltInDataContract"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Runtime::Serialization::SpecialTypeDataContract
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Runtime::Serialization::SpecialTypeDataContract
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper {
    __cordl_parent: crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper,
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Runtime.Serialization";
    const CLASS_NAME: &'static str = "SpecialTypeDataContract/SpecialTypeDataContractCriticalHelper";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "System.Runtime.Serialization",
                        "SpecialTypeDataContract/SpecialTypeDataContractCriticalHelper",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "System.Runtime.Serialization",
                            "SpecialTypeDataContract/SpecialTypeDataContractCriticalHelper"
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
    feature = "System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
)]
impl std::ops::Deref
for crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper {
    type Target = crate::System::Runtime::Serialization::DataContract_DataContractCriticalHelper;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(
    feature = "System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
)]
impl std::ops::DerefMut
for crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(
    feature = "System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
)]
impl crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper {
    pub fn New(
        _cordl_type: quest_hook::libil2cpp::Gc<crate::System::Type>,
        name: quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
        ns: quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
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
                            (
                                quest_hook::libil2cpp::Gc<crate::System::Type>,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Xml::XmlDictionaryString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Xml::XmlDictionaryString,
                                >,
                            ),
                            (),
                            (),
                            3usize,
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
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (_cordl_type, name, ns))?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        _cordl_type: quest_hook::libil2cpp::Gc<crate::System::Type>,
        name: quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
        ns: quest_hook::libil2cpp::Gc<crate::System::Xml::XmlDictionaryString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<
                &'static quest_hook::libil2cpp::MethodInfo,
            > = std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<crate::System::Type>,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Xml::XmlDictionaryString,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Xml::XmlDictionaryString,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (_cordl_type, name, ns))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
for crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Serialization+SpecialTypeDataContract+SpecialTypeDataContractCriticalHelper"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
for crate::System::Runtime::Serialization::SpecialTypeDataContract_SpecialTypeDataContractCriticalHelper {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
