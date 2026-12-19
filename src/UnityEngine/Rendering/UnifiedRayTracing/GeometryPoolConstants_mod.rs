#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolConstants")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GeometryPoolConstants {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolConstants")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolConstants
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.Rendering.UnifiedRayTracing";
    const CLASS_NAME: &'static str = "GeometryPoolConstants";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "UnityEngine.Rendering.UnifiedRayTracing",
                "GeometryPoolConstants",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "UnityEngine.Rendering.UnifiedRayTracing", "GeometryPoolConstants"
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
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolConstants")]
impl std::ops::Deref for crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolConstants {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolConstants")]
impl std::ops::DerefMut
    for crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolConstants
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolConstants")]
impl crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolConstants {
    pub const GeoPoolIndexByteSize: i32 = 4i32;
    pub const GeoPoolNormalByteOffset: i32 = 28i32;
    pub const GeoPoolNormalByteSize: i32 = 4i32;
    pub const GeoPoolPosByteOffset: i32 = 0i32;
    pub const GeoPoolPosByteSize: i32 = 12i32;
    pub const GeoPoolUV0ByteOffset: i32 = 12i32;
    pub const GeoPoolUV0ByteSize: i32 = 8i32;
    pub const GeoPoolUV1ByteOffset: i32 = 20i32;
    pub const GeoPoolUV1ByteSize: i32 = 8i32;
    pub const GeoPoolVertexByteSize: i32 = 32i32;
    pub const UvFieldSizeInDWords: i32 = 2i32;
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolConstants")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolConstants
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GeometryPoolConstants")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPoolConstants
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
