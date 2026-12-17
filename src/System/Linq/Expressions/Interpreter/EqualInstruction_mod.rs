#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EqualInstruction")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct EqualInstruction {
    __cordl_parent: crate::System::Linq::Expressions::Interpreter::Instruction,
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EqualInstruction")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Linq::Expressions::Interpreter::EqualInstruction
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Linq.Expressions.Interpreter";
    const CLASS_NAME: &'static str = "EqualInstruction";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Linq.Expressions.Interpreter",
                "EqualInstruction",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Linq.Expressions.Interpreter", "EqualInstruction"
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
#[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction")]
impl std::ops::Deref for crate::System::Linq::Expressions::Interpreter::EqualInstruction {
    type Target = crate::System::Linq::Expressions::Interpreter::Instruction;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction")]
impl std::ops::DerefMut for crate::System::Linq::Expressions::Interpreter::EqualInstruction {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction")]
impl crate::System::Linq::Expressions::Interpreter::EqualInstruction {
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualBoolean")]
    pub type EqualBoolean =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualBoolean;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualBooleanLiftedToNull"
    )]
    pub type EqualBooleanLiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualBooleanLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualByte")]
    pub type EqualByte = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualByte;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualByteLiftedToNull")]
    pub type EqualByteLiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualByteLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualChar")]
    pub type EqualChar = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualChar;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualCharLiftedToNull")]
    pub type EqualCharLiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualCharLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualDouble")]
    pub type EqualDouble =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualDouble;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualDoubleLiftedToNull")]
    pub type EqualDoubleLiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualDoubleLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt16")]
    pub type EqualInt16 =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt16;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt16LiftedToNull")]
    pub type EqualInt16LiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt16LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt32")]
    pub type EqualInt32 =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt32;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt32LiftedToNull")]
    pub type EqualInt32LiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt32LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt64")]
    pub type EqualInt64 =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt64;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt64LiftedToNull")]
    pub type EqualInt64LiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt64LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualReference")]
    pub type EqualReference =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualReference;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualSByte")]
    pub type EqualSByte =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualSByte;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualSByteLiftedToNull")]
    pub type EqualSByteLiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualSByteLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualSingle")]
    pub type EqualSingle =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualSingle;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualSingleLiftedToNull")]
    pub type EqualSingleLiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualSingleLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt16")]
    pub type EqualUInt16 =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt16;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt16LiftedToNull")]
    pub type EqualUInt16LiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt16LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt32")]
    pub type EqualUInt32 =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt32;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt32LiftedToNull")]
    pub type EqualUInt32LiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt32LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt64")]
    pub type EqualUInt64 =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt64;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt64LiftedToNull")]
    pub type EqualUInt64LiftedToNull =
        crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt64LiftedToNull;
    pub fn Create(
        _cordl_type: quest_hook::libil2cpp::Gc<crate::System::Type>,
        liftedToNull: bool,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<crate::System::Type>, bool),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Linq::Expressions::Interpreter::Instruction,
                            >,
                            2usize,
                        >("Create")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Create",
                                2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Linq::Expressions::Interpreter::Instruction,
        > = unsafe { cordl_method_info.invoke_unchecked((), (_cordl_type, liftedToNull))? };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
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
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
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
    pub fn get_ConsumedStack(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 4u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    4u16, "get_ConsumedStack"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_InstructionName(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 9u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    9u16, "get_InstructionName"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_ProducedStack(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    5u16, "get_ProducedStack"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EqualInstruction")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Linq::Expressions::Interpreter::EqualInstruction
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EqualInstruction")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Linq::Expressions::Interpreter::EqualInstruction
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
