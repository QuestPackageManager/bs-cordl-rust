#[cfg(feature = "cordl_class_CloudsMeshGenerator")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct CloudsMeshGenerator {
    __cordl_parent: crate::UnityEngine::MonoBehaviour,
    pub _meshFilter: quest_hook::libil2cpp::Gc<crate::UnityEngine::MeshFilter>,
    pub _meshName: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub _pauseGenerator: bool,
    pub _bottomPushEnabled: bool,
    pub _bottomPushDistance: f32,
    pub _bottomScaleTopBottom: crate::UnityEngine::Vector2,
    pub _bottomHorizontalScale: f32,
    pub _drawRingGizmos: bool,
    pub _prohibitedRadii: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius,
        >,
    >,
    pub _meshSize: crate::UnityEngine::Vector2,
    pub _sizeRandomness: f32,
    pub _ratioRandomness: f32,
    pub _perMeshRadiusOffset: f32,
    pub _possibleColors: quest_hook::libil2cpp::Gc<crate::UnityEngine::Gradient>,
    pub _randomSeed: i32,
    pub _heightRandomness: f32,
    pub _ringRotationRandomness: f32,
    pub _ringCount: i32,
    pub _meshesPerRadius: f32,
    pub _radiusCloseFar: crate::UnityEngine::Vector2,
    pub _sizeCloseFar: crate::UnityEngine::Vector2,
    pub _heightCloseFar: quest_hook::libil2cpp::Gc<crate::UnityEngine::AnimationCurve>,
    pub _lowPolyThreshold: f32,
    pub _flipNormals: bool,
    pub _curveMesh: bool,
    pub _clouds: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::CloudsMeshGenerator_Cloud>,
    >,
    pub _meshCount: i32,
    pub _vertexCount: i32,
    pub _generatedMesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
    pub _meshBounds: crate::UnityEngine::Bounds,
    pub _radiusChunks: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk>,
    >,
    pub _rings: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::CloudsMeshGenerator_Ring>,
    >,
    pub _sortedProhibitedRadii: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius,
        >,
    >,
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::CloudsMeshGenerator {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "CloudsMeshGenerator";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "CloudsMeshGenerator")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "CloudsMeshGenerator"))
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
#[cfg(feature = "CloudsMeshGenerator")]
impl std::ops::Deref for crate::GlobalNamespace::CloudsMeshGenerator {
    type Target = crate::UnityEngine::MonoBehaviour;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "CloudsMeshGenerator")]
impl std::ops::DerefMut for crate::GlobalNamespace::CloudsMeshGenerator {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "CloudsMeshGenerator")]
impl crate::GlobalNamespace::CloudsMeshGenerator {
    #[cfg(feature = "CloudsMeshGenerator+Cloud")]
    pub type Cloud = crate::GlobalNamespace::CloudsMeshGenerator_Cloud;
    #[cfg(feature = "CloudsMeshGenerator+ProhibitedRadius")]
    pub type ProhibitedRadius = crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius;
    #[cfg(feature = "CloudsMeshGenerator+RadiusChunk")]
    pub type RadiusChunk = crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk;
    #[cfg(feature = "CloudsMeshGenerator+Ring")]
    pub type Ring = crate::GlobalNamespace::CloudsMeshGenerator_Ring;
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
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::CloudsMeshGenerator {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::CloudsMeshGenerator {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Cloud")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct CloudsMeshGenerator_Cloud {
    pub precisionOpaqueMesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
    pub lowPolyMesh: quest_hook::libil2cpp::Gc<crate::UnityEngine::Mesh>,
    pub sizeModifier: f32,
    pub bottomThreshold: f32,
    pub weight: i32,
    pub precisionVertexCount: i32,
    pub lowPolyVertexCount: i32,
    pub generatedCount: i32,
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Cloud")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::CloudsMeshGenerator_Cloud {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "CloudsMeshGenerator/Cloud";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "CloudsMeshGenerator/Cloud")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "CloudsMeshGenerator/Cloud"))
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Cloud")]
unsafe impl quest_hook::libil2cpp::Argument for crate::GlobalNamespace::CloudsMeshGenerator_Cloud {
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Cloud")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::GlobalNamespace::CloudsMeshGenerator_Cloud {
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Cloud")]
unsafe impl quest_hook::libil2cpp::Returned for crate::GlobalNamespace::CloudsMeshGenerator_Cloud {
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Cloud")]
unsafe impl quest_hook::libil2cpp::Return for crate::GlobalNamespace::CloudsMeshGenerator_Cloud {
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Cloud")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::CloudsMeshGenerator_Cloud
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "CloudsMeshGenerator+Cloud")]
impl crate::GlobalNamespace::CloudsMeshGenerator_Cloud {}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+ProhibitedRadius")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct CloudsMeshGenerator_ProhibitedRadius {
    pub transform: quest_hook::libil2cpp::Gc<crate::UnityEngine::Transform>,
    pub distance: f32,
    pub radius: f32,
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+ProhibitedRadius")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "CloudsMeshGenerator/ProhibitedRadius";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "CloudsMeshGenerator/ProhibitedRadius")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "CloudsMeshGenerator/ProhibitedRadius"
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+ProhibitedRadius")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+ProhibitedRadius")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+ProhibitedRadius")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+ProhibitedRadius")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+ProhibitedRadius")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "CloudsMeshGenerator+ProhibitedRadius")]
impl crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius {}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+RadiusChunk")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct CloudsMeshGenerator_RadiusChunk {
    pub normalizedStart: f32,
    pub normalizedEnd: f32,
    pub absoluteStart: f32,
    pub absoluteEnd: f32,
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+RadiusChunk")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "CloudsMeshGenerator/RadiusChunk";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "CloudsMeshGenerator/RadiusChunk")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "CloudsMeshGenerator/RadiusChunk"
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+RadiusChunk")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+RadiusChunk")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+RadiusChunk")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+RadiusChunk")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+RadiusChunk")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "CloudsMeshGenerator+RadiusChunk")]
impl crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk {}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Ring")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct CloudsMeshGenerator_Ring {
    pub radius: f32,
    pub normalizedRadius: f32,
    pub meshCount: i32,
    pub cloudIDs: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    pub sizeMultiplier: f32,
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Ring")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::CloudsMeshGenerator_Ring {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "CloudsMeshGenerator/Ring";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "CloudsMeshGenerator/Ring")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "CloudsMeshGenerator/Ring"))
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Ring")]
unsafe impl quest_hook::libil2cpp::Argument for crate::GlobalNamespace::CloudsMeshGenerator_Ring {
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Ring")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::GlobalNamespace::CloudsMeshGenerator_Ring {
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Ring")]
unsafe impl quest_hook::libil2cpp::Returned for crate::GlobalNamespace::CloudsMeshGenerator_Ring {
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Ring")]
unsafe impl quest_hook::libil2cpp::Return for crate::GlobalNamespace::CloudsMeshGenerator_Ring {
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
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Ring")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::CloudsMeshGenerator_Ring
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "CloudsMeshGenerator+Ring")]
impl crate::GlobalNamespace::CloudsMeshGenerator_Ring {}
