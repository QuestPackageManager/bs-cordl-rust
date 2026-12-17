#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld {
    pub m_Index1: u16,
    pub m_Generation: u16,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
unsafe impl quest_hook::libil2cpp::Return for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld {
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld {
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
    pub type DrawColors = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
    pub type DrawContactType = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawContactType;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
    pub type DrawFillOptions = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
    pub type DrawOptions = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawOptions;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
    pub type DrawResults = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
    pub type SimulationType = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_SimulationType;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
    pub type TransformPlane = crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
    pub type TransformWriteMode =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode;
    pub fn DrawAllWorlds(
        drawAABB: crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("DrawAllWorlds")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DrawAllWorlds", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (drawAABB))? };
        Ok(__cordl_ret.into())
    }
    pub fn Equals_Il2CppObject0(
        &mut self,
        obj: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = __cordl_declaring_class;
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| panic!("no vtable method found for slot {} of {}", 0u16, "Equals"));
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (obj))? };
        Ok(__cordl_ret.into())
    }
    pub fn Equals_PhysicsWorld1(
        &mut self,
        other: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld),
                            (),
                            bool,
                            1usize,
                        >("Equals")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), "Equals",
                                1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (other))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetHashCode(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = __cordl_declaring_class;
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
    pub fn SendBodyUpdateCallbacks(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "SendBodyUpdateCallbacks",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SendBodyUpdateCallbacks",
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
    pub fn SendContactCallbacks(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "SendContactCallbacks",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SendContactCallbacks",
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
    pub fn SendJointThresholdCallbacks(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "SendJointThresholdCallbacks",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SendJointThresholdCallbacks",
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
    pub fn SendTriggerCallbacks(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "SendTriggerCallbacks",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SendTriggerCallbacks",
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
    pub fn SetTransformWriteTweens(
        &mut self,
        transformWriteTweens: crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(crate::System::ReadOnlySpan_1<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "SetTransformWriteTweens"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetTransformWriteTweens",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (transformWriteTweens))? };
        Ok(__cordl_ret.into())
    }
    pub fn ToString(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = __cordl_declaring_class;
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 3u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 3u16, "ToString")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_bypassLowLevel() -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), bool, 0usize>("get_bypassLowLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_bypassLowLevel",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_isRenderingAllowed() -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), bool, 0usize>("get_isRenderingAllowed")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_isRenderingAllowed",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_isValid(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), bool, 0usize>("get_isValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_isValid",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
impl AsRef<crate::System::IEquatable_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>>
    for quest_hook::libil2cpp::BoxedValue<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>
{
    fn as_ref(
        &self,
    ) -> &crate::System::IEquatable_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld")]
impl AsMut<crate::System::IEquatable_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>>
    for quest_hook::libil2cpp::BoxedValue<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::System::IEquatable_1<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld> {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld_DrawColors {
    pub transformAxisX: crate::UnityEngine::Color,
    pub transformAxisY: crate::UnityEngine::Color,
    pub bodyBad: crate::UnityEngine::Color,
    pub bodyDisabled: crate::UnityEngine::Color,
    pub bodyAwake: crate::UnityEngine::Color,
    pub bodyStatic: crate::UnityEngine::Color,
    pub bodyKinematic: crate::UnityEngine::Color,
    pub bodyTimeOfImpactEvent: crate::UnityEngine::Color,
    pub bodyFastCollisions: crate::UnityEngine::Color,
    pub bodyMovingFast: crate::UnityEngine::Color,
    pub bodySpeedCapped: crate::UnityEngine::Color,
    pub shapeTrigger: crate::UnityEngine::Color,
    pub shapeOther: crate::UnityEngine::Color,
    pub shapeBounds: crate::UnityEngine::Color,
    pub contactSpeculative: crate::UnityEngine::Color,
    pub contactAdded: crate::UnityEngine::Color,
    pub contactPersisted: crate::UnityEngine::Color,
    pub contactNormal: crate::UnityEngine::Color,
    pub contactImpulse: crate::UnityEngine::Color,
    pub contactFriction: crate::UnityEngine::Color,
    pub solverIsland: crate::UnityEngine::Color,
    pub m_ConstraintGraph:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawColors";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawColors",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawColors"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors {
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray")]
    pub type ConstraintGraphArray =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray;
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld_DrawColors_ConstraintGraphArray {
    pub graphConstraint0: crate::UnityEngine::Color,
    pub graphConstraint1: crate::UnityEngine::Color,
    pub graphConstraint2: crate::UnityEngine::Color,
    pub graphConstraint3: crate::UnityEngine::Color,
    pub graphConstraint4: crate::UnityEngine::Color,
    pub graphConstraint5: crate::UnityEngine::Color,
    pub graphConstraint6: crate::UnityEngine::Color,
    pub graphConstraint7: crate::UnityEngine::Color,
    pub graphConstraint8: crate::UnityEngine::Color,
    pub graphConstraint9: crate::UnityEngine::Color,
    pub graphConstraint10: crate::UnityEngine::Color,
    pub graphConstraint11: crate::UnityEngine::Color,
    pub graphConstraint12: crate::UnityEngine::Color,
    pub graphConstraint13: crate::UnityEngine::Color,
    pub graphConstraint14: crate::UnityEngine::Color,
    pub graphConstraint15: crate::UnityEngine::Color,
    pub graphConstraint16: crate::UnityEngine::Color,
    pub graphConstraint17: crate::UnityEngine::Color,
    pub graphConstraint18: crate::UnityEngine::Color,
    pub graphConstraint19: crate::UnityEngine::Color,
    pub graphConstraint20: crate::UnityEngine::Color,
    pub graphConstraint21: crate::UnityEngine::Color,
    pub graphConstraint22: crate::UnityEngine::Color,
    pub graphConstraint23: crate::UnityEngine::Color,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawColors/ConstraintGraphArray";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawColors/ConstraintGraphArray",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawColors/ConstraintGraphArray"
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawColors+ConstraintGraphArray")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawColors_ConstraintGraphArray {}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum PhysicsWorld_DrawContactType {
    #[cfg_attr(feature = "derive_Default", default)]
    AnchorA = 2i32,
    AnchorB = 3i32,
    Average = 4i32,
    Point = 1i32,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawContactType
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawContactType";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawContactType",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawContactType"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawContactType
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawContactType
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawContactType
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawContactType")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawContactType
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum PhysicsWorld_DrawFillOptions {
    #[cfg_attr(feature = "derive_Default", default)]
    All = 7i32,
    Interior = 1i32,
    Orientation = 4i32,
    Outline = 2i32,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawFillOptions";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawFillOptions",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawFillOptions"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawFillOptions")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum PhysicsWorld_DrawOptions {
    #[cfg_attr(feature = "derive_Default", default)]
    AllBodies = 16i32,
    AllContactFriction = 2048i32,
    AllContactImpulse = 1024i32,
    AllContactNormal = 512i32,
    AllContactPoints = 256i32,
    AllCustom = 4096i32,
    AllJoints = 128i32,
    AllShapeBounds = 64i32,
    AllShapes = 32i32,
    AllSolverIslands = 8192i32,
    DefaultAll = 4256i32,
    DefaultSelected = 4106i32,
    Off = 0i32,
    SelectedBodies = 1i32,
    SelectedJoints = 8i32,
    SelectedShapeBounds = 4i32,
    SelectedShapes = 2i32,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawOptions
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawOptions";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawOptions",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawOptions"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawOptions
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawOptions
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawOptions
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawOptions")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawOptions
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld_DrawResults {
    pub m_PolygonGeometryElements:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
    pub m_CircleGeometryElements:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
    pub m_CapsuleGeometryElements:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
    pub m_LineElements:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
    pub m_PointElements:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawResults";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawResults",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults {
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
    )]
    pub type CapsuleGeometryElement =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement")]
    pub type CircleGeometryElement =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
    pub type LineElement =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
    pub type PointElement =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement;
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
    )]
    pub type PolygonGeometryElement =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement;
    pub fn ToString(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = __cordl_declaring_class;
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 3u16)
            .unwrap_or_else(|| {
                panic!("no vtable method found for slot {} of {}", 3u16, "ToString")
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_capsuleGeometryArray(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::Unity::Collections::NativeArray_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement,
                            >,
                            0usize,
                        >("get_capsuleGeometryArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_capsuleGeometryArray", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_circleGeometryArray(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::Unity::Collections::NativeArray_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement,
                            >,
                            0usize,
                        >("get_circleGeometryArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_circleGeometryArray", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_lineArray(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::Unity::Collections::NativeArray_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement,
                            >,
                            0usize,
                        >("get_lineArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_lineArray", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_pointArray(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::Unity::Collections::NativeArray_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement,
                            >,
                            0usize,
                        >("get_pointArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_pointArray", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_polygonGeometryArray(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::Unity::Collections::NativeArray_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement,
                            >,
                            0usize,
                        >("get_polygonGeometryArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_polygonGeometryArray", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::Unity::Collections::NativeArray_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld_DrawResults_CapsuleGeometryElement {
    pub transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
    pub radius: f32,
    pub length: f32,
    pub elementDepth: f32,
    pub drawFillOptions: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions,
    pub color: crate::UnityEngine::Color,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawResults/CapsuleGeometryElement";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawResults/CapsuleGeometryElement",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D",
                    "PhysicsWorld/DrawResults/CapsuleGeometryElement"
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CapsuleGeometryElement")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CapsuleGeometryElement {
    pub fn Size() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("Size")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Size",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld_DrawResults_CircleGeometryElement {
    pub transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
    pub radius: f32,
    pub elementDepth: f32,
    pub drawFillOptions: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions,
    pub color: crate::UnityEngine::Color,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawResults/CircleGeometryElement";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawResults/CircleGeometryElement",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D",
                    "PhysicsWorld/DrawResults/CircleGeometryElement"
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+CircleGeometryElement")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_CircleGeometryElement {
    pub fn Size() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("Size")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Size",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld_DrawResults_LineElement {
    pub transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
    pub length: f32,
    pub elementDepth: f32,
    pub color: crate::UnityEngine::Color,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawResults/LineElement";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawResults/LineElement",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults/LineElement"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+LineElement")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_LineElement {
    pub fn Size() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("Size")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Size",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld_DrawResults_PointElement {
    pub position: crate::UnityEngine::Vector2,
    pub radius: f32,
    pub elementDepth: f32,
    pub color: crate::UnityEngine::Color,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawResults/PointElement";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawResults/PointElement",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/DrawResults/PointElement"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PointElement")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PointElement {
    pub fn Size() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("Size")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Size",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsWorld_DrawResults_PolygonGeometryElement {
    pub transform: crate::UnityEngine::LowLevelPhysics2D::PhysicsTransform,
    pub p0: crate::UnityEngine::Vector2,
    pub p1: crate::UnityEngine::Vector2,
    pub p2: crate::UnityEngine::Vector2,
    pub p3: crate::UnityEngine::Vector2,
    pub p4: crate::UnityEngine::Vector2,
    pub p5: crate::UnityEngine::Vector2,
    pub p6: crate::UnityEngine::Vector2,
    pub p7: crate::UnityEngine::Vector2,
    pub count: i32,
    pub radius: f32,
    pub elementDepth: f32,
    pub drawFillOptions: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawFillOptions,
    pub color: crate::UnityEngine::Color,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/DrawResults/PolygonGeometryElement";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/DrawResults/PolygonGeometryElement",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D",
                    "PhysicsWorld/DrawResults/PolygonGeometryElement"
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement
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
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsWorld+DrawResults+PolygonGeometryElement")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_DrawResults_PolygonGeometryElement {
    pub fn Size() -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), i32, 0usize>("Size")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Size",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum PhysicsWorld_SimulationType {
    #[cfg_attr(feature = "derive_Default", default)]
    FixedUpdate = 0i32,
    Script = 2i32,
    Update = 1i32,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_SimulationType
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/SimulationType";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/SimulationType",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/SimulationType"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_SimulationType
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_SimulationType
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_SimulationType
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+SimulationType")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_SimulationType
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum PhysicsWorld_TransformPlane {
    #[cfg_attr(feature = "derive_Default", default)]
    XY = 0i32,
    XZ = 1i32,
    ZY = 2i32,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/TransformPlane";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/TransformPlane",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/TransformPlane"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformPlane")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformPlane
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum PhysicsWorld_TransformWriteMode {
    #[cfg_attr(feature = "derive_Default", default)]
    Fast2D = 1i32,
    Off = 0i32,
    Slow3D = 2i32,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsWorld/TransformWriteMode";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsWorld/TransformWriteMode",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsWorld/TransformWriteMode"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsWorld+TransformWriteMode")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld_TransformWriteMode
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
