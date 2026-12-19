#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+EaseTypeConvertor")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct EaseTypeConvertor {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+EaseTypeConvertor")]
unsafe impl quest_hook::libil2cpp::Type for crate::BeatmapSaveDataCommon::EaseTypeConvertor {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatmapSaveDataCommon";
    const CLASS_NAME: &'static str = "EaseTypeConvertor";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("BeatmapSaveDataCommon", "EaseTypeConvertor")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "BeatmapSaveDataCommon", "EaseTypeConvertor"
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
#[cfg(feature = "BeatmapSaveDataCommon+EaseTypeConvertor")]
impl std::ops::Deref for crate::BeatmapSaveDataCommon::EaseTypeConvertor {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapSaveDataCommon+EaseTypeConvertor")]
impl std::ops::DerefMut for crate::BeatmapSaveDataCommon::EaseTypeConvertor {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapSaveDataCommon+EaseTypeConvertor")]
impl crate::BeatmapSaveDataCommon::EaseTypeConvertor {
    pub fn Convert(
        easeType: crate::GlobalNamespace::EaseType,
    ) -> quest_hook::libil2cpp::Result<crate::BeatmapSaveDataCommon::EaseType> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::GlobalNamespace::EaseType),
                            (),
                            crate::BeatmapSaveDataCommon::EaseType,
                            1usize,
                        >("Convert")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "Convert", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::BeatmapSaveDataCommon::EaseType =
            unsafe { cordl_method_info.invoke_unchecked((), (easeType))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+EaseTypeConvertor")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatmapSaveDataCommon::EaseTypeConvertor
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+EaseTypeConvertor")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatmapSaveDataCommon::EaseTypeConvertor
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
