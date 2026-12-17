#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsDistanceJointDefinition {
    pub m_BodyA: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
    pub m_BodyB: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
    pub m_LocalAnchorA: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
    pub m_LocalAnchorB: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
    pub m_Distance: f32,
    pub m_EnableSpring: bool,
    pub m_SpringFrequency: f32,
    pub m_SpringDamping: f32,
    pub m_SpringLowerForce: f32,
    pub m_SpringUpperForce: f32,
    pub m_EnableMotor: bool,
    pub m_MotorSpeed: f32,
    pub m_MaxMotorForce: f32,
    pub m_EnableLimit: bool,
    pub m_MinDistanceLimit: f32,
    pub m_MaxDistanceLimit: f32,
    pub m_ForceThreshold: f32,
    pub m_TorqueThreshold: f32,
    pub m_TuningFrequency: f32,
    pub m_TuningDamping: f32,
    pub m_DrawScale: f32,
    pub m_CollideConnected: bool,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsDistanceJointDefinition";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsDistanceJointDefinition",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsDistanceJointDefinition"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsDistanceJointDefinition")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition {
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
    pub fn _ctor__cordl_bool1(
        &mut self,
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(bool), (), quest_hook::libil2cpp::Void, 1usize>(".ctor")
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
            unsafe { cordl_method_info.invoke_unchecked(self, (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn get_defaultDefinition() -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition,
                            0usize,
                        >("get_defaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_defaultDefinition", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
