#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PhysicsLowLevelScripting2D {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsLowLevelScripting2D";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsLowLevelScripting2D",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsLowLevelScripting2D"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
impl std::ops::Deref for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
impl std::ops::DerefMut for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D {
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer")]
    pub type PhysicsBuffer =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer;
    pub fn DistanceJoint_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition,
                            1usize,
                        >("DistanceJoint_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DistanceJoint_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn DistanceJoint_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                bool,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsDistanceJointDefinition,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("DistanceJoint_GetDefaultDefinition_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "DistanceJoint_GetDefaultDefinition_Injected", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn FixedJoint_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition,
                            1usize,
                        >("FixedJoint_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "FixedJoint_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn FixedJoint_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsFixedJointDefinition,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "FixedJoint_GetDefaultDefinition_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "FixedJoint_GetDefaultDefinition_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn HingeJoint_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition,
                            1usize,
                        >("HingeJoint_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "HingeJoint_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn HingeJoint_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsHingeJointDefinition,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "HingeJoint_GetDefaultDefinition_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "HingeJoint_GetDefaultDefinition_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsAABB_IsValid(
        aabb: crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB),
                            (),
                            bool,
                            1usize,
                        >("PhysicsAABB_IsValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsAABB_IsValid", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (aabb))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsAABB_IsValid_Injected(
        aabb: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB,
                        >), (), bool, 1usize>("PhysicsAABB_IsValid_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsAABB_IsValid_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (aabb))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsBody_GetBodyType(
        body: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsBody),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType,
                            1usize,
                        >("PhysicsBody_GetBodyType")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsBody_GetBodyType", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType =
            unsafe { cordl_method_info.invoke_unchecked((), (body))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsBody_GetBodyType_Injected(
        body: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
                            >),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType,
                            1usize,
                        >("PhysicsBody_GetBodyType_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsBody_GetBodyType_Injected", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_BodyType =
            unsafe { cordl_method_info.invoke_unchecked((), (body))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsBody_GetCallbackTarget(
        body: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsBody),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            1usize,
                        >("PhysicsBody_GetCallbackTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsBody_GetCallbackTarget", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked((), (body))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsBody_GetCallbackTarget_Injected(
        body: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            1usize,
                        >("PhysicsBody_GetCallbackTarget_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsBody_GetCallbackTarget_Injected", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked((), (body))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsBody_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition,
                            1usize,
                        >("PhysicsBody_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsBody_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsBody_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsBodyDefinition,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "PhysicsBody_GetDefaultDefinition_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsBody_GetDefaultDefinition_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsBody_IsValid(
        body: crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsBody),
                            (),
                            bool,
                            1usize,
                        >("PhysicsBody_IsValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsBody_IsValid", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (body))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsBody_IsValid_Injected(
        body: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsBody>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsBody,
                        >), (), bool, 1usize>("PhysicsBody_IsValid_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsBody_IsValid_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (body))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsChain_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition,
                            1usize,
                        >("PhysicsChain_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsChain_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsChain_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsChainDefinition,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "PhysicsChain_GetDefaultDefinition_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsChain_GetDefaultDefinition_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsContactId_IsValid(
        contactId: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId),
                            (),
                            bool,
                            1usize,
                        >("PhysicsContactId_IsValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsContactId_IsValid", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (contactId))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsContactId_IsValid_Injected(
        contactId: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId,
        >,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ContactId,
                        >), (), bool, 1usize>(
                            "PhysicsContactId_IsValid_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsContactId_IsValid_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (contactId))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsGlobal_GetBypassLowLevel() -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), bool, 0usize>(
                            "PhysicsGlobal_GetBypassLowLevel",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsGlobal_GetBypassLowLevel",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsGlobal_IsRenderingAllowed() -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), bool, 0usize>(
                            "PhysicsGlobal_IsRenderingAllowed",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsGlobal_IsRenderingAllowed",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsGlobal_PopulateWorldTransformWrite(
        world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
        transformAccessArrayIntPtr: crate::System::IntPtr,
        transformWriteTweensArray: crate::System::Span_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                crate::System::IntPtr,
                                crate::System::Span_1<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween,
                                >,
                            ),
                            (),
                            i32,
                            3usize,
                        >("PhysicsGlobal_PopulateWorldTransformWrite")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsGlobal_PopulateWorldTransformWrite", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (world, transformAccessArrayIntPtr, transformWriteTweensArray),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsGlobal_PopulateWorldTransformWrite_Injected(
        world: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>,
        transformAccessArrayIntPtr: crate::System::IntPtr,
        transformWriteTweensArray: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                            >,
                            crate::System::IntPtr,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                        ), (), i32, 3usize>(
                            "PhysicsGlobal_PopulateWorldTransformWrite_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsGlobal_PopulateWorldTransformWrite_Injected",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (world, transformAccessArrayIntPtr, transformWriteTweensArray),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsJoint_GetCallbackTarget(
        joint: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            1usize,
                        >("PhysicsJoint_GetCallbackTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsJoint_GetCallbackTarget", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked((), (joint))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsJoint_GetCallbackTarget_Injected(
        joint: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            1usize,
                        >("PhysicsJoint_GetCallbackTarget_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsJoint_GetCallbackTarget_Injected", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked((), (joint))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsJoint_GetJointType(
        joint: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType,
                            1usize,
                        >("PhysicsJoint_GetJointType")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsJoint_GetJointType", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType =
            unsafe { cordl_method_info.invoke_unchecked((), (joint))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsJoint_GetJointType_Injected(
        joint: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint,
                            >),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType,
                            1usize,
                        >("PhysicsJoint_GetJointType_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsJoint_GetJointType_Injected", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint_JointType =
            unsafe { cordl_method_info.invoke_unchecked((), (joint))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsJoint_IsValid(
        joint: crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint),
                            (),
                            bool,
                            1usize,
                        >("PhysicsJoint_IsValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsJoint_IsValid", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (joint))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsJoint_IsValid_Injected(
        joint: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsJoint,
                        >), (), bool, 1usize>(
                            "PhysicsJoint_IsValid_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsJoint_IsValid_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (joint))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsMath_Atan2(y: f32, x: f32) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(f32, f32), (), f32, 2usize>("PhysicsMath_Atan2")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsMath_Atan2",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (y, x))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsRotate_CreateAngle(
        angle: f32,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (f32),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
                            1usize,
                        >("PhysicsRotate_CreateAngle")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsRotate_CreateAngle", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate =
            unsafe { cordl_method_info.invoke_unchecked((), (angle))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsRotate_CreateAngle_Injected(
        angle: f32,
        ret: quest_hook::libil2cpp::ByRefMut<crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            f32,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "PhysicsRotate_CreateAngle_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsRotate_CreateAngle_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (angle, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsRotate_GetAngle(
        rotate: crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate),
                            (),
                            f32,
                            1usize,
                        >("PhysicsRotate_GetAngle")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsRotate_GetAngle", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (rotate))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsRotate_GetAngle_Injected(
        rotate: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate>,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
                        >), (), f32, 1usize>(
                            "PhysicsRotate_GetAngle_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsRotate_GetAngle_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked((), (rotate))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsRotate_IsValid(
        rotation: crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate),
                            (),
                            bool,
                            1usize,
                        >("PhysicsRotate_IsValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsRotate_IsValid", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (rotation))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsRotate_IsValid_Injected(
        rotation: quest_hook::libil2cpp::ByRef<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
        >,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsRotate,
                        >), (), bool, 1usize>(
                            "PhysicsRotate_IsValid_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsRotate_IsValid_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (rotation))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_GetCallbackTarget(
        shape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsShape),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            1usize,
                        >("PhysicsShape_GetCallbackTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsShape_GetCallbackTarget", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked((), (shape))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_GetCallbackTarget_Injected(
        shape: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppObject,
                            >,
                            1usize,
                        >("PhysicsShape_GetCallbackTarget_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsShape_GetCallbackTarget_Injected", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject> =
            unsafe { cordl_method_info.invoke_unchecked((), (shape))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition,
                            1usize,
                        >("PhysicsShape_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsShape_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsShapeDefinition,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "PhysicsShape_GetDefaultDefinition_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsShape_GetDefaultDefinition_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_GetDefaultSurfaceMaterial() -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial,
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
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial,
                            0usize,
                        >("PhysicsShape_GetDefaultSurfaceMaterial")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsShape_GetDefaultSurfaceMaterial", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial =
            unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_GetDefaultSurfaceMaterial_Injected(
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRefMut<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_SurfaceMaterial,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "PhysicsShape_GetDefaultSurfaceMaterial_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsShape_GetDefaultSurfaceMaterial_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_GetShapeType(
        shape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsShape),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType,
                            1usize,
                        >("PhysicsShape_GetShapeType")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsShape_GetShapeType", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType =
            unsafe { cordl_method_info.invoke_unchecked((), (shape))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_GetShapeType_Injected(
        shape: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
                            >),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType,
                            1usize,
                        >("PhysicsShape_GetShapeType_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsShape_GetShapeType_Injected", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape_ShapeType =
            unsafe { cordl_method_info.invoke_unchecked((), (shape))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_IsValid(
        shape: crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsShape),
                            (),
                            bool,
                            1usize,
                        >("PhysicsShape_IsValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsShape_IsValid", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (shape))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsShape_IsValid_Injected(
        shape: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsShape>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsShape,
                        >), (), bool, 1usize>(
                            "PhysicsShape_IsValid_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsShape_IsValid_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (shape))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_DrawAllWorlds(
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
                        >("PhysicsWorld_DrawAllWorlds")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_DrawAllWorlds", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (drawAABB))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_DrawAllWorlds_Injected(
        drawAABB: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsAABB,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "PhysicsWorld_DrawAllWorlds_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsWorld_DrawAllWorlds_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (drawAABB))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetBodyUpdateCallbackTargets(
        world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
        allocator: crate::Unity::Collections::Allocator,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                crate::Unity::Collections::Allocator,
                            ),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets,
                            2usize,
                        >("PhysicsWorld_GetBodyUpdateCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetBodyUpdateCallbackTargets", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets = unsafe {
            cordl_method_info.invoke_unchecked((), (world, allocator))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetBodyUpdateCallbackTargets_Injected(
        world: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>,
        allocator: crate::Unity::Collections::Allocator,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >("PhysicsWorld_GetBodyUpdateCallbackTargets_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetBodyUpdateCallbackTargets_Injected", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (world, allocator, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetContactCallbackTargets(
        world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
        allocator: crate::Unity::Collections::Allocator,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                crate::Unity::Collections::Allocator,
                            ),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets,
                            2usize,
                        >("PhysicsWorld_GetContactCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetContactCallbackTargets", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets = unsafe {
            cordl_method_info.invoke_unchecked((), (world, allocator))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetContactCallbackTargets_Injected(
        world: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>,
        allocator: crate::Unity::Collections::Allocator,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >("PhysicsWorld_GetContactCallbackTargets_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetContactCallbackTargets_Injected", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (world, allocator, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition,
                            1usize,
                        >("PhysicsWorld_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorldDefinition,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "PhysicsWorld_GetDefaultDefinition_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsWorld_GetDefaultDefinition_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetJointThresholdCallbackTargets(
        world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
        allocator: crate::Unity::Collections::Allocator,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                crate::Unity::Collections::Allocator,
                            ),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets,
                            2usize,
                        >("PhysicsWorld_GetJointThresholdCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetJointThresholdCallbackTargets", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets = unsafe {
            cordl_method_info.invoke_unchecked((), (world, allocator))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetJointThresholdCallbackTargets_Injected(
        world: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>,
        allocator: crate::Unity::Collections::Allocator,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >("PhysicsWorld_GetJointThresholdCallbackTargets_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetJointThresholdCallbackTargets_Injected",
                                3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (world, allocator, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetRenderMaterial(
        editorResourceName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        playerResourceName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (), quest_hook::libil2cpp::Gc<crate::UnityEngine::Material>, 2usize>(
                            "PhysicsWorld_GetRenderMaterial",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsWorld_GetRenderMaterial",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Material> = unsafe {
            cordl_method_info.invoke_unchecked((), (editorResourceName, playerResourceName))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetRenderMaterial_Injected(
        editorResourceName: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
        playerResourceName: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
    ) -> quest_hook::libil2cpp::Result<crate::System::IntPtr> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                        ), (), crate::System::IntPtr, 2usize>(
                            "PhysicsWorld_GetRenderMaterial_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsWorld_GetRenderMaterial_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: crate::System::IntPtr = unsafe {
            cordl_method_info.invoke_unchecked((), (editorResourceName, playerResourceName))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetTriggerCallbackTargets(
        world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
        allocator: crate::Unity::Collections::Allocator,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                crate::Unity::Collections::Allocator,
                            ),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets,
                            2usize,
                        >("PhysicsWorld_GetTriggerCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetTriggerCallbackTargets", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets = unsafe {
            cordl_method_info.invoke_unchecked((), (world, allocator))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_GetTriggerCallbackTargets_Injected(
        world: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>,
        allocator: crate::Unity::Collections::Allocator,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                quest_hook::libil2cpp::ByRef<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                >,
                                crate::Unity::Collections::Allocator,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            3usize,
                        >("PhysicsWorld_GetTriggerCallbackTargets_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_GetTriggerCallbackTargets_Injected", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (world, allocator, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_IsValid(
        world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld),
                            (),
                            bool,
                            1usize,
                        >("PhysicsWorld_IsValid")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_IsValid", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (world))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_IsValid_Injected(
        world: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::ByRef<
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                        >), (), bool, 1usize>(
                            "PhysicsWorld_IsValid_Injected"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsWorld_IsValid_Injected",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), (world))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_SetTransformWriteTweens(
        world: crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
        transformWriteTweens: crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                                crate::System::ReadOnlySpan_1<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsBody_TransformWriteTween,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("PhysicsWorld_SetTransformWriteTweens")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "PhysicsWorld_SetTransformWriteTweens", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (world, transformWriteTweens))? };
        Ok(__cordl_ret.into())
    }
    pub fn PhysicsWorld_SetTransformWriteTweens_Injected(
        world: quest_hook::libil2cpp::ByRef<crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld>,
        transformWriteTweens: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::Bindings::ManagedSpanWrapper,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::ByRef<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWorld,
                            >,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::Bindings::ManagedSpanWrapper,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "PhysicsWorld_SetTransformWriteTweens_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PhysicsWorld_SetTransformWriteTweens_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (world, transformWriteTweens))? };
        Ok(__cordl_ret.into())
    }
    pub fn RelativeJoint_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition,
                            1usize,
                        >("RelativeJoint_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "RelativeJoint_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn RelativeJoint_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (
                                bool,
                                quest_hook::libil2cpp::ByRefMut<
                                    crate::UnityEngine::LowLevelPhysics2D::PhysicsRelativeJointDefinition,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("RelativeJoint_GetDefaultDefinition_Injected")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "RelativeJoint_GetDefaultDefinition_Injected", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn SliderJoint_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition,
                            1usize,
                        >("SliderJoint_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SliderJoint_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn SliderJoint_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsSliderJointDefinition,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "SliderJoint_GetDefaultDefinition_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SliderJoint_GetDefaultDefinition_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
    pub fn WheelJoint_GetDefaultDefinition(
        useSettings: bool,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (bool),
                            (),
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition,
                            1usize,
                        >("WheelJoint_GetDefaultDefinition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "WheelJoint_GetDefaultDefinition", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings))? };
        Ok(__cordl_ret.into())
    }
    pub fn WheelJoint_GetDefaultDefinition_Injected(
        useSettings: bool,
        ret: quest_hook::libil2cpp::ByRefMut<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            bool,
                            quest_hook::libil2cpp::ByRefMut<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsWheelJointDefinition,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(
                            "WheelJoint_GetDefaultDefinition_Injected",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "WheelJoint_GetDefaultDefinition_Injected",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked((), (useSettings, ret))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsLowLevelScripting2D_PhysicsBuffer {
    pub m_Buffer: crate::System::IntPtr,
    pub m_Size: i32,
    pub m_Allocator: crate::Unity::Collections::Allocator,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsLowLevelScripting2D/PhysicsBuffer";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsLowLevelScripting2D/PhysicsBuffer",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsLowLevelScripting2D/PhysicsBuffer"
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer {
    pub fn Dispose(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Dispose")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Dispose",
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
    pub fn ToNativeArray<T>(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::Unity::Collections::NativeArray_1<T>>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD
                .get::<
                    (Self, (T)),
                >(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (T),
                            crate::Unity::Collections::NativeArray_1<T>,
                            0usize,
                        >("ToNativeArray")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "ToNativeArray", 0usize
                            )
                        });
                    __cordl_base_method
                        .make_generic::<(T)>()
                        .unwrap_or_else(|e| {
                            panic!(
                                "failed to instantiate generic method {}: {e:?}",
                                "ToNativeArray"
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "generic method instantiation returned no method for {}",
                                "ToNativeArray"
                            )
                        })
                })
        };
        let __cordl_ret: crate::Unity::Collections::NativeArray_1<T> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn ToReadOnlySpan<T>(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::System::ReadOnlySpan_1<T>>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (T), crate::System::ReadOnlySpan_1<T>, 0usize>(
                            "ToReadOnlySpan",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ToReadOnlySpan",
                                0usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "ToReadOnlySpan"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "ToReadOnlySpan"
                        )
                    })
            })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<T> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn ToSpan<T>(&mut self) -> quest_hook::libil2cpp::Result<crate::System::Span_1<T>>
    where
        T: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (T))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (T), crate::System::Span_1<T>, 0usize>("ToSpan")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ToSpan",
                                0usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(T)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "ToSpan")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "ToSpan"
                        )
                    })
            })
        };
        let __cordl_ret: crate::System::Span_1<T> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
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
    pub fn get_IsEmpty(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), bool, 0usize>("get_IsEmpty")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_IsEmpty",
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer")]
impl AsRef<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
    >
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsLowLevelScripting2D+PhysicsBuffer")]
impl AsMut<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
    >
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
