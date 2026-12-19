#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NotEqualInstruction")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct NotEqualInstruction {
    __cordl_parent: crate::System::Linq::Expressions::Interpreter::Instruction,
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NotEqualInstruction")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Linq::Expressions::Interpreter::NotEqualInstruction
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Linq.Expressions.Interpreter";
    const CLASS_NAME: &'static str = "NotEqualInstruction";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Linq.Expressions.Interpreter",
                "NotEqualInstruction",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Linq.Expressions.Interpreter", "NotEqualInstruction"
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
#[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction")]
impl std::ops::Deref for crate::System::Linq::Expressions::Interpreter::NotEqualInstruction {
    type Target = crate::System::Linq::Expressions::Interpreter::Instruction;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction")]
impl std::ops::DerefMut for crate::System::Linq::Expressions::Interpreter::NotEqualInstruction {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction")]
impl crate::System::Linq::Expressions::Interpreter::NotEqualInstruction {
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualBoolean")]
    pub type NotEqualBoolean =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualBoolean;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualByte")]
    pub type NotEqualByte =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualByte;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualByteLiftedToNull"
    )]
    pub type NotEqualByteLiftedToNull =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualByteLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualChar")]
    pub type NotEqualChar =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualChar;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualCharLiftedToNull"
    )]
    pub type NotEqualCharLiftedToNull =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualCharLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualDouble")]
    pub type NotEqualDouble =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualDouble;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualDoubleLiftedToNull"
    )]
    pub type NotEqualDoubleLiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualDoubleLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt16")]
    pub type NotEqualInt16 =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt16;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt16LiftedToNull"
    )]
    pub type NotEqualInt16LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt16LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt32")]
    pub type NotEqualInt32 =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt32;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt32LiftedToNull"
    )]
    pub type NotEqualInt32LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt32LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt64")]
    pub type NotEqualInt64 =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt64;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt64LiftedToNull"
    )]
    pub type NotEqualInt64LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt64LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualReference")]
    pub type NotEqualReference =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualReference;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSByte")]
    pub type NotEqualSByte =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualSByte;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSByteLiftedToNull"
    )]
    pub type NotEqualSByteLiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualSByteLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSingle")]
    pub type NotEqualSingle =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualSingle;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSingleLiftedToNull"
    )]
    pub type NotEqualSingleLiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualSingleLiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt16")]
    pub type NotEqualUInt16 =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt16;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt16LiftedToNull"
    )]
    pub type NotEqualUInt16LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt16LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt32")]
    pub type NotEqualUInt32 =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt32;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt32LiftedToNull"
    )]
    pub type NotEqualUInt32LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt32LiftedToNull;
    #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt64")]
    pub type NotEqualUInt64 =
        crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt64;
    #[cfg(
        feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt64LiftedToNull"
    )]
    pub type NotEqualUInt64LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt64LiftedToNull;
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
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NotEqualInstruction")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Linq::Expressions::Interpreter::NotEqualInstruction
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NotEqualInstruction")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Linq::Expressions::Interpreter::NotEqualInstruction
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
