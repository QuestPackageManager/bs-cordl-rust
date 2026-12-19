#[cfg(feature = "cordl_class_GameplayModifiersConfiguration")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GameplayModifiersConfiguration {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::GameplayModifiersConfiguration {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "GameplayModifiersConfiguration";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "GameplayModifiersConfiguration")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "GameplayModifiersConfiguration"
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
#[cfg(feature = "GameplayModifiersConfiguration")]
impl std::ops::Deref for crate::GlobalNamespace::GameplayModifiersConfiguration {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "GameplayModifiersConfiguration")]
impl std::ops::DerefMut for crate::GlobalNamespace::GameplayModifiersConfiguration {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "GameplayModifiersConfiguration")]
impl crate::GlobalNamespace::GameplayModifiersConfiguration {
    #[cfg(feature = "GameplayModifiersConfiguration+CutAngleTolerance")]
    pub type CutAngleTolerance =
        crate::GlobalNamespace::GameplayModifiersConfiguration_CutAngleTolerance;
    #[cfg(feature = "GameplayModifiersConfiguration+NoteUniformScale")]
    pub type NoteUniformScale =
        crate::GlobalNamespace::GameplayModifiersConfiguration_NoteUniformScale;
    #[cfg(feature = "GameplayModifiersConfiguration+SongSpeed")]
    pub type SongSpeed = crate::GlobalNamespace::GameplayModifiersConfiguration_SongSpeed;
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::GameplayModifiersConfiguration
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::GameplayModifiersConfiguration
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+CutAngleTolerance")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GameplayModifiersConfiguration_CutAngleTolerance {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+CutAngleTolerance")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::GameplayModifiersConfiguration_CutAngleTolerance
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "GameplayModifiersConfiguration/CutAngleTolerance";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "GameplayModifiersConfiguration/CutAngleTolerance",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "GameplayModifiersConfiguration/CutAngleTolerance"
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
#[cfg(feature = "GameplayModifiersConfiguration+CutAngleTolerance")]
impl std::ops::Deref for crate::GlobalNamespace::GameplayModifiersConfiguration_CutAngleTolerance {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "GameplayModifiersConfiguration+CutAngleTolerance")]
impl std::ops::DerefMut
    for crate::GlobalNamespace::GameplayModifiersConfiguration_CutAngleTolerance
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "GameplayModifiersConfiguration+CutAngleTolerance")]
impl crate::GlobalNamespace::GameplayModifiersConfiguration_CutAngleTolerance {
    pub const kDefault: f32 = 60f32;
    pub const kStrict: f32 = 40f32;
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+CutAngleTolerance")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::GameplayModifiersConfiguration_CutAngleTolerance
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+CutAngleTolerance")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::GameplayModifiersConfiguration_CutAngleTolerance
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+NoteUniformScale")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GameplayModifiersConfiguration_NoteUniformScale {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+NoteUniformScale")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::GameplayModifiersConfiguration_NoteUniformScale
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "GameplayModifiersConfiguration/NoteUniformScale";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "GameplayModifiersConfiguration/NoteUniformScale",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "GameplayModifiersConfiguration/NoteUniformScale"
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
#[cfg(feature = "GameplayModifiersConfiguration+NoteUniformScale")]
impl std::ops::Deref for crate::GlobalNamespace::GameplayModifiersConfiguration_NoteUniformScale {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "GameplayModifiersConfiguration+NoteUniformScale")]
impl std::ops::DerefMut
    for crate::GlobalNamespace::GameplayModifiersConfiguration_NoteUniformScale
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "GameplayModifiersConfiguration+NoteUniformScale")]
impl crate::GlobalNamespace::GameplayModifiersConfiguration_NoteUniformScale {
    pub const kDefault: f32 = 1f32;
    pub const kSmall: f32 = 0.5f32;
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+NoteUniformScale")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::GameplayModifiersConfiguration_NoteUniformScale
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+NoteUniformScale")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::GameplayModifiersConfiguration_NoteUniformScale
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+SongSpeed")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GameplayModifiersConfiguration_SongSpeed {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+SongSpeed")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::GameplayModifiersConfiguration_SongSpeed
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "GameplayModifiersConfiguration/SongSpeed";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "GameplayModifiersConfiguration/SongSpeed")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "GameplayModifiersConfiguration/SongSpeed"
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
#[cfg(feature = "GameplayModifiersConfiguration+SongSpeed")]
impl std::ops::Deref for crate::GlobalNamespace::GameplayModifiersConfiguration_SongSpeed {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "GameplayModifiersConfiguration+SongSpeed")]
impl std::ops::DerefMut for crate::GlobalNamespace::GameplayModifiersConfiguration_SongSpeed {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "GameplayModifiersConfiguration+SongSpeed")]
impl crate::GlobalNamespace::GameplayModifiersConfiguration_SongSpeed {
    pub const kFaster: f32 = 1.2f32;
    pub const kNormal: f32 = 1f32;
    pub const kSlower: f32 = 0.85f32;
    pub const kSuperFast: f32 = 1.5f32;
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+SongSpeed")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::GameplayModifiersConfiguration_SongSpeed
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GameplayModifiersConfiguration+SongSpeed")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::GameplayModifiersConfiguration_SongSpeed
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
