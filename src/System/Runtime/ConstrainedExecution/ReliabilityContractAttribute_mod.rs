#[cfg(feature = "cordl_class_System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct ReliabilityContractAttribute {
    __cordl_parent: crate::System::Attribute,
    pub _ConsistencyGuarantee_k__BackingField:
        crate::System::Runtime::ConstrainedExecution::Consistency,
    pub _Cer_k__BackingField: crate::System::Runtime::ConstrainedExecution::Cer,
}
#[cfg(feature = "cordl_class_System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Runtime::ConstrainedExecution::ReliabilityContractAttribute
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Runtime.ConstrainedExecution";
    const CLASS_NAME: &'static str = "ReliabilityContractAttribute";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Runtime.ConstrainedExecution",
                "ReliabilityContractAttribute",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Runtime.ConstrainedExecution", "ReliabilityContractAttribute"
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
#[cfg(feature = "System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
impl std::ops::Deref
    for crate::System::Runtime::ConstrainedExecution::ReliabilityContractAttribute
{
    type Target = crate::System::Attribute;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
impl std::ops::DerefMut
    for crate::System::Runtime::ConstrainedExecution::ReliabilityContractAttribute
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
impl crate::System::Runtime::ConstrainedExecution::ReliabilityContractAttribute {
    pub fn New(
        consistencyGuarantee: crate::System::Runtime::ConstrainedExecution::Consistency,
        cer: crate::System::Runtime::ConstrainedExecution::Cer,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        crate::System::Runtime::ConstrainedExecution::Consistency,
                        crate::System::Runtime::ConstrainedExecution::Cer,
                    ), (), (), 2usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (consistencyGuarantee, cer))?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        consistencyGuarantee: crate::System::Runtime::ConstrainedExecution::Consistency,
        cer: crate::System::Runtime::ConstrainedExecution::Cer,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::System::Runtime::ConstrainedExecution::Consistency,
                            crate::System::Runtime::ConstrainedExecution::Cer,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (consistencyGuarantee, cer))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Runtime::ConstrainedExecution::ReliabilityContractAttribute
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Runtime+ConstrainedExecution+ReliabilityContractAttribute")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Runtime::ConstrainedExecution::ReliabilityContractAttribute
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
