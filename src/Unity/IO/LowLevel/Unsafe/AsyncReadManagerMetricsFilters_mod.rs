#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AsyncReadManagerMetricsFilters {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub TypeIDs: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u64>>,
    pub States: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<crate::Unity::IO::LowLevel::Unsafe::ProcessingState>,
    >,
    pub ReadTypes: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<crate::Unity::IO::LowLevel::Unsafe::FileReadType>,
    >,
    pub PriorityLevels: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<crate::Unity::IO::LowLevel::Unsafe::Priority>,
    >,
    pub Subsystems: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            crate::Unity::IO::LowLevel::Unsafe::AssetLoadingSubsystem,
        >,
    >,
}
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::Unity::IO::LowLevel::Unsafe::AsyncReadManagerMetricsFilters
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "Unity.IO.LowLevel.Unsafe";
    const CLASS_NAME: &'static str = "AsyncReadManagerMetricsFilters";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "Unity.IO.LowLevel.Unsafe",
                "AsyncReadManagerMetricsFilters",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "Unity.IO.LowLevel.Unsafe", "AsyncReadManagerMetricsFilters"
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
#[cfg(feature = "Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
impl std::ops::Deref for crate::Unity::IO::LowLevel::Unsafe::AsyncReadManagerMetricsFilters {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
impl std::ops::DerefMut for crate::Unity::IO::LowLevel::Unsafe::AsyncReadManagerMetricsFilters {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
impl crate::Unity::IO::LowLevel::Unsafe::AsyncReadManagerMetricsFilters {}
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::IO::LowLevel::Unsafe::AsyncReadManagerMetricsFilters
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+AsyncReadManagerMetricsFilters")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::Unity::IO::LowLevel::Unsafe::AsyncReadManagerMetricsFilters
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
