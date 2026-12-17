#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct InitializeLocalInstruction {
    __cordl_parent: crate::System::Linq::Expressions::Interpreter::LocalAccessInstruction,
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Linq.Expressions.Interpreter";
    const CLASS_NAME: &'static str = "InitializeLocalInstruction";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Linq.Expressions.Interpreter",
                "InitializeLocalInstruction",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Linq.Expressions.Interpreter", "InitializeLocalInstruction"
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
#[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
impl std::ops::Deref for crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction {
    type Target = crate::System::Linq::Expressions::Interpreter::LocalAccessInstruction;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
impl std::ops::DerefMut
    for crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
impl crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction {
    #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableBox")]
    pub type ImmutableBox =
        crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_ImmutableBox;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableRefBox"
    )]
    pub type ImmutableRefBox =
        crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_ImmutableRefBox;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableValue"
    )]
    pub type ImmutableValue =
        crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_ImmutableValue;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+MutableBox")]
    pub type MutableBox =
        crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_MutableBox;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+MutableValue")]
    pub type MutableValue =
        crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_MutableValue;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+Parameter")]
    pub type Parameter =
        crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_Parameter;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ParameterBox")]
    pub type ParameterBox =
        crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_ParameterBox;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+Reference")]
    pub type Reference =
        crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_Reference;
    pub fn New(index: i32) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(i32), (), (), 1usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (index))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        index: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(i32), (), quest_hook::libil2cpp::Void, 1usize>(".ctor")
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
            unsafe { cordl_method_info.invoke_unchecked(self, (index))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
