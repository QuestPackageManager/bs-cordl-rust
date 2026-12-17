#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks {}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks"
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks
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
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks {
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets")]
    pub type BodyUpdateCallbackTargets =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets")]
    pub type ContactCallbackTargets =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
    type IBodyUpdateCallback =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
    type IContactCallback =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback")]
    type IContactFilterCallback =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactFilterCallback;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback")]
    type IJointThresholdCallback =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
    type IPreSolveCallback =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IPreSolveCallback;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
    type ITriggerCallback =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets")]
    pub type JointThresholdCallbackTargets =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets;
    #[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets")]
    pub type TriggerCallbackTargets =
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets;
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_BodyUpdateCallbackTargets {
    pub m_BodyUpdateCallbackTargets:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/BodyUpdateCallbackTargets";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/BodyUpdateCallbackTargets",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/BodyUpdateCallbackTargets"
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets {
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
    )]
    pub type BodyUpdateTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget;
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
    pub fn get_bodyUpdateCallbackTargets(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget,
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
                            crate::System::ReadOnlySpan_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget,
                            >,
                            0usize,
                        >("get_bodyUpdateCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_bodyUpdateCallbackTargets", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets")]
impl AsRef<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets,
    >
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets")]
impl AsMut<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets,
    >
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
    pub m_BodyUpdateEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/BodyUpdateCallbackTargets/BodyUpdateTarget";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.LowLevelPhysics2D",
                        "PhysicsCallbacks/BodyUpdateCallbackTargets/BodyUpdateTarget",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.LowLevelPhysics2D",
                            "PhysicsCallbacks/BodyUpdateCallbackTargets/BodyUpdateTarget"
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
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
unsafe impl quest_hook::libil2cpp::Argument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
unsafe impl quest_hook::libil2cpp::Parameter
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
unsafe impl quest_hook::libil2cpp::Returned
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(
                quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()),
            )
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
unsafe impl quest_hook::libil2cpp::Return
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+BodyUpdateCallbackTargets+BodyUpdateTarget"
)]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_BodyUpdateCallbackTargets_BodyUpdateTarget {
    pub fn get_bodyTarget(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback,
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
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback,
                            >,
                            0usize,
                        >("get_bodyTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_bodyTarget", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_bodyUpdateEvent(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent,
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
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent,
                            0usize,
                        >("get_bodyUpdateEvent")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_bodyUpdateEvent", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent = unsafe {
            cordl_method_info.invoke_unchecked(self, ())?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_ContactCallbackTargets {
    pub m_BeginCallbackTargets:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
    pub m_EndCallbackTargets:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/ContactCallbackTargets";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/ContactCallbackTargets",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/ContactCallbackTargets"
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets {
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
    )]
    pub type ContactBeginTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget;
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
    )]
    pub type ContactEndTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget;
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
    pub fn get_BeginCallbackTargets(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget,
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
                            crate::System::ReadOnlySpan_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget,
                            >,
                            0usize,
                        >("get_BeginCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_BeginCallbackTargets", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_EndCallbackTargets(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget,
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
                            crate::System::ReadOnlySpan_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget,
                            >,
                            0usize,
                        >("get_EndCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_EndCallbackTargets", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets")]
impl AsRef<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets,
    >
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets")]
impl AsMut<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets,
    >
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
    pub m_BeginEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/ContactCallbackTargets/ContactBeginTarget";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.LowLevelPhysics2D",
                        "PhysicsCallbacks/ContactCallbackTargets/ContactBeginTarget",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.LowLevelPhysics2D",
                            "PhysicsCallbacks/ContactCallbackTargets/ContactBeginTarget"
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
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Argument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Parameter
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Returned
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(
                quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()),
            )
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Return
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactBeginTarget"
)]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactBeginTarget {
    pub fn get_beginEvent(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent,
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
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent,
                            0usize,
                        >("get_beginEvent")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_beginEvent", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent = unsafe {
            cordl_method_info.invoke_unchecked(self, ())?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_shapeTargetA(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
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
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
                            >,
                            0usize,
                        >("get_shapeTargetA")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_shapeTargetA", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_shapeTargetB(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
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
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
                            >,
                            0usize,
                        >("get_shapeTargetB")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_shapeTargetB", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget {
    pub m_EndEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/ContactCallbackTargets/ContactEndTarget";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.LowLevelPhysics2D",
                        "PhysicsCallbacks/ContactCallbackTargets/ContactEndTarget",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.LowLevelPhysics2D",
                            "PhysicsCallbacks/ContactCallbackTargets/ContactEndTarget"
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
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Argument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Parameter
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Returned
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(
                quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()),
            )
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Return
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ContactCallbackTargets+ContactEndTarget"
)]
impl
    crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ContactCallbackTargets_ContactEndTarget
{
    pub fn get_endEvent(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent,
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
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent,
                            0usize,
                        >("get_endEvent")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_endEvent", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_shapeTargetA(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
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
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
                            >,
                            0usize,
                        >("get_shapeTargetA")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_shapeTargetA", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_shapeTargetB(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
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
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
                            >,
                            0usize,
                        >("get_shapeTargetB")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_shapeTargetB", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct PhysicsCallbacks_IBodyUpdateCallback {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/IBodyUpdateCallback";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/IBodyUpdateCallback",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IBodyUpdateCallback"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
impl std::ops::Deref
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback {
    pub fn OnBodyUpdate2D(
        &mut self,
        bodyUpdateEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_BodyUpdateEvent,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "OnBodyUpdate2D"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (bodyUpdateEvent))? };
        Ok(__cordl_ret.into())
    }
    pub fn try_cast(object: &quest_hook::libil2cpp::Il2CppObject) -> Option<&Self> {
        match <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class()) {
            true => Some(unsafe {
                &*(object as *const quest_hook::libil2cpp::Il2CppObject as *const Self)
            }),
            false => None,
        }
    }
    pub fn try_cast_mut(object: &mut quest_hook::libil2cpp::Il2CppObject) -> Option<&mut Self> {
        let __cordl_matches =
            <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class());
        match __cordl_matches {
            true => Some(unsafe {
                &mut *(object as *mut quest_hook::libil2cpp::Il2CppObject as *mut Self)
            }),
            false => None,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IBodyUpdateCallback")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IBodyUpdateCallback
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct PhysicsCallbacks_IContactCallback {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/IContactCallback";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/IContactCallback",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IContactCallback"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
impl std::ops::Deref for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback {
    pub fn OnContactBegin2D(
        &mut self,
        beginEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactBeginEvent,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "OnContactBegin2D"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (beginEvent))? };
        Ok(__cordl_ret.into())
    }
    pub fn OnContactEnd2D(
        &mut self,
        endEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactEndEvent,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 1u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    1u16, "OnContactEnd2D"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (endEvent))? };
        Ok(__cordl_ret.into())
    }
    pub fn try_cast(object: &quest_hook::libil2cpp::Il2CppObject) -> Option<&Self> {
        match <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class()) {
            true => Some(unsafe {
                &*(object as *const quest_hook::libil2cpp::Il2CppObject as *const Self)
            }),
            false => None,
        }
    }
    pub fn try_cast_mut(object: &mut quest_hook::libil2cpp::Il2CppObject) -> Option<&mut Self> {
        let __cordl_matches =
            <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class());
        match __cordl_matches {
            true => Some(unsafe {
                &mut *(object as *mut quest_hook::libil2cpp::Il2CppObject as *mut Self)
            }),
            false => None,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactCallback")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactCallback
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct PhysicsCallbacks_IContactFilterCallback {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactFilterCallback
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/IContactFilterCallback";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/IContactFilterCallback",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IContactFilterCallback"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback")]
impl std::ops::Deref
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactFilterCallback
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactFilterCallback
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactFilterCallback {
    pub fn OnContactFilter2D(
        &mut self,
        contactFilterEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_ContactFilterEvent,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "OnContactFilter2D"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked(self, (contactFilterEvent))? };
        Ok(__cordl_ret.into())
    }
    pub fn try_cast(object: &quest_hook::libil2cpp::Il2CppObject) -> Option<&Self> {
        match <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class()) {
            true => Some(unsafe {
                &*(object as *const quest_hook::libil2cpp::Il2CppObject as *const Self)
            }),
            false => None,
        }
    }
    pub fn try_cast_mut(object: &mut quest_hook::libil2cpp::Il2CppObject) -> Option<&mut Self> {
        let __cordl_matches =
            <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class());
        match __cordl_matches {
            true => Some(unsafe {
                &mut *(object as *mut quest_hook::libil2cpp::Il2CppObject as *mut Self)
            }),
            false => None,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactFilterCallback
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IContactFilterCallback"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IContactFilterCallback
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct PhysicsCallbacks_IJointThresholdCallback {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/IJointThresholdCallback";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/IJointThresholdCallback",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IJointThresholdCallback"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback")]
impl std::ops::Deref
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback
{
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback {
    pub fn OnJointThreshold2D(
        &mut self,
        thresholdEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "OnJointThreshold2D"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (thresholdEvent))? };
        Ok(__cordl_ret.into())
    }
    pub fn try_cast(object: &quest_hook::libil2cpp::Il2CppObject) -> Option<&Self> {
        match <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class()) {
            true => Some(unsafe {
                &*(object as *const quest_hook::libil2cpp::Il2CppObject as *const Self)
            }),
            false => None,
        }
    }
    pub fn try_cast_mut(object: &mut quest_hook::libil2cpp::Il2CppObject) -> Option<&mut Self> {
        let __cordl_matches =
            <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class());
        match __cordl_matches {
            true => Some(unsafe {
                &mut *(object as *mut quest_hook::libil2cpp::Il2CppObject as *mut Self)
            }),
            false => None,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IJointThresholdCallback"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct PhysicsCallbacks_IPreSolveCallback {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IPreSolveCallback
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/IPreSolveCallback";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/IPreSolveCallback",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/IPreSolveCallback"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
impl std::ops::Deref for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IPreSolveCallback {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IPreSolveCallback
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IPreSolveCallback {
    pub fn OnPreSolve2D(
        &mut self,
        preSolveEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_PreSolveEvent,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "OnPreSolve2D"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked(self, (preSolveEvent))? };
        Ok(__cordl_ret.into())
    }
    pub fn try_cast(object: &quest_hook::libil2cpp::Il2CppObject) -> Option<&Self> {
        match <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class()) {
            true => Some(unsafe {
                &*(object as *const quest_hook::libil2cpp::Il2CppObject as *const Self)
            }),
            false => None,
        }
    }
    pub fn try_cast_mut(object: &mut quest_hook::libil2cpp::Il2CppObject) -> Option<&mut Self> {
        let __cordl_matches =
            <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class());
        match __cordl_matches {
            true => Some(unsafe {
                &mut *(object as *mut quest_hook::libil2cpp::Il2CppObject as *mut Self)
            }),
            false => None,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IPreSolveCallback
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+IPreSolveCallback")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IPreSolveCallback
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct PhysicsCallbacks_ITriggerCallback {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/ITriggerCallback";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/ITriggerCallback",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/ITriggerCallback"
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
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
impl std::ops::Deref for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
impl std::ops::DerefMut
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback {
    pub fn OnTriggerBegin2D(
        &mut self,
        beginEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "OnTriggerBegin2D"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (beginEvent))? };
        Ok(__cordl_ret.into())
    }
    pub fn OnTriggerEnd2D(
        &mut self,
        endEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 1u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    1u16, "OnTriggerEnd2D"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (endEvent))? };
        Ok(__cordl_ret.into())
    }
    pub fn try_cast(object: &quest_hook::libil2cpp::Il2CppObject) -> Option<&Self> {
        match <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class()) {
            true => Some(unsafe {
                &*(object as *const quest_hook::libil2cpp::Il2CppObject as *const Self)
            }),
            false => None,
        }
    }
    pub fn try_cast_mut(object: &mut quest_hook::libil2cpp::Il2CppObject) -> Option<&mut Self> {
        let __cordl_matches =
            <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(object.class());
        match __cordl_matches {
            true => Some(unsafe {
                &mut *(object as *mut quest_hook::libil2cpp::Il2CppObject as *mut Self)
            }),
            false => None,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+ITriggerCallback")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_JointThresholdCallbackTargets {
    pub m_JointThresholdCallbackTargets:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/JointThresholdCallbackTargets";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/JointThresholdCallbackTargets",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D",
                    "PhysicsCallbacks/JointThresholdCallbackTargets"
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets {
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
    )]
    pub type JointThresholdTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget;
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
    pub fn get_jointThresholdCallbackTargets(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget,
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
                            crate::System::ReadOnlySpan_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget,
                            >,
                            0usize,
                        >("get_jointThresholdCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_jointThresholdCallbackTargets", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets")]
impl AsRef<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets,
    >
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets")]
impl AsMut<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets,
    >
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
    pub m_JointThresholdEvent:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/JointThresholdCallbackTargets/JointThresholdTarget";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.LowLevelPhysics2D",
                        "PhysicsCallbacks/JointThresholdCallbackTargets/JointThresholdTarget",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.LowLevelPhysics2D",
                            "PhysicsCallbacks/JointThresholdCallbackTargets/JointThresholdTarget"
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
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
unsafe impl quest_hook::libil2cpp::Argument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
unsafe impl quest_hook::libil2cpp::Parameter
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
unsafe impl quest_hook::libil2cpp::Returned
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(
                quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()),
            )
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
unsafe impl quest_hook::libil2cpp::Return
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+JointThresholdCallbackTargets+JointThresholdTarget"
)]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_JointThresholdCallbackTargets_JointThresholdTarget {
    pub fn get_jointTarget(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback,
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
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback,
                            >,
                            0usize,
                        >("get_jointTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_jointTarget", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_IJointThresholdCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_jointThresholdEvent(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent,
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
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent,
                            0usize,
                        >("get_jointThresholdEvent")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_jointThresholdEvent", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_JointThresholdEvent = unsafe {
            cordl_method_info.invoke_unchecked(self, ())?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_TriggerCallbackTargets {
    pub m_BeginCallbackTargets:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
    pub m_EndCallbackTargets:
        crate::UnityEngine::LowLevelPhysics2D::PhysicsLowLevelScripting2D_PhysicsBuffer,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/TriggerCallbackTargets";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.LowLevelPhysics2D",
                "PhysicsCallbacks/TriggerCallbackTargets",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.LowLevelPhysics2D", "PhysicsCallbacks/TriggerCallbackTargets"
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::Return
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets")]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets {
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
    )]
    pub type TriggerBeginTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget;
    #[cfg(
        feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
    )]
    pub type TriggerEndTarget = crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget;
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
    pub fn get_BeginCallbackTargets(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget,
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
                            crate::System::ReadOnlySpan_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget,
                            >,
                            0usize,
                        >("get_BeginCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_BeginCallbackTargets", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_EndCallbackTargets(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget,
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
                            crate::System::ReadOnlySpan_1<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget,
                            >,
                            0usize,
                        >("get_EndCallbackTargets")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_EndCallbackTargets", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::ReadOnlySpan_1<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets")]
impl AsRef<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets,
    >
{
    fn as_ref(&self) -> &crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets")]
impl AsMut<crate::System::IDisposable>
    for quest_hook::libil2cpp::BoxedValue<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets,
    >
{
    fn as_mut(&mut self) -> &mut crate::System::IDisposable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
    pub m_BeginEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/TriggerCallbackTargets/TriggerBeginTarget";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.LowLevelPhysics2D",
                        "PhysicsCallbacks/TriggerCallbackTargets/TriggerBeginTarget",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.LowLevelPhysics2D",
                            "PhysicsCallbacks/TriggerCallbackTargets/TriggerBeginTarget"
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
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Argument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Parameter
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Returned
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(
                quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()),
            )
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::Return
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerBeginTarget"
)]
impl crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerBeginTarget {
    pub fn get_beginEvent(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent,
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
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent,
                            0usize,
                        >("get_beginEvent")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_beginEvent", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerBeginEvent = unsafe {
            cordl_method_info.invoke_unchecked(self, ())?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_triggerShapeTarget(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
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
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
                            >,
                            0usize,
                        >("get_triggerShapeTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_triggerShapeTarget", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_visitorShapeTarget(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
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
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
                            >,
                            0usize,
                        >("get_visitorShapeTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_visitorShapeTarget", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget {
    pub m_EndEvent: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent,
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Type
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "UnityEngine.LowLevelPhysics2D";
    const CLASS_NAME: &'static str = "PhysicsCallbacks/TriggerCallbackTargets/TriggerEndTarget";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<
            &'static quest_hook::libil2cpp::Il2CppClass,
        > = ::std::sync::OnceLock::new();
        CLASS
            .get_or_init(|| {
                quest_hook::libil2cpp::Il2CppClass::find(
                        "UnityEngine.LowLevelPhysics2D",
                        "PhysicsCallbacks/TriggerCallbackTargets/TriggerEndTarget",
                    )
                    .unwrap_or_else(|| {
                        panic!(
                            "Class {}.{} not found", "UnityEngine.LowLevelPhysics2D",
                            "PhysicsCallbacks/TriggerCallbackTargets/TriggerEndTarget"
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
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class()
                .is_assignable_from(ty.class())
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Argument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Parameter
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Returned
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(
                quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()),
            )
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
unsafe impl quest_hook::libil2cpp::Return
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget {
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
    feature = "cordl_class_UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
unsafe impl quest_hook::libil2cpp::ThisArgument
for crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(
    feature = "UnityEngine+LowLevelPhysics2D+PhysicsCallbacks+TriggerCallbackTargets+TriggerEndTarget"
)]
impl
    crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_TriggerCallbackTargets_TriggerEndTarget
{
    pub fn get_endEvent(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent,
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
                            crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent,
                            0usize,
                        >("get_endEvent")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_endEvent", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::LowLevelPhysics2D::PhysicsEvents_TriggerEndEvent =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_triggerShapeTarget(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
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
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
                            >,
                            0usize,
                        >("get_triggerShapeTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_triggerShapeTarget", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_visitorShapeTarget(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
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
                            quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
                            >,
                            0usize,
                        >("get_visitorShapeTarget")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_visitorShapeTarget", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::UnityEngine::LowLevelPhysics2D::PhysicsCallbacks_ITriggerCallback,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
