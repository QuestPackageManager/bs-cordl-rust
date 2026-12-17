#[cfg(feature = "cordl_class_HMUI+RoundedCornersDirectionExtensions")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct RoundedCornersDirectionExtensions {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_HMUI+RoundedCornersDirectionExtensions")]
unsafe impl quest_hook::libil2cpp::Type for crate::HMUI::RoundedCornersDirectionExtensions {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "HMUI";
    const CLASS_NAME: &'static str = "RoundedCornersDirectionExtensions";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("HMUI", "RoundedCornersDirectionExtensions")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "HMUI", "RoundedCornersDirectionExtensions"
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
#[cfg(feature = "HMUI+RoundedCornersDirectionExtensions")]
impl std::ops::Deref for crate::HMUI::RoundedCornersDirectionExtensions {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "HMUI+RoundedCornersDirectionExtensions")]
impl std::ops::DerefMut for crate::HMUI::RoundedCornersDirectionExtensions {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "HMUI+RoundedCornersDirectionExtensions")]
impl crate::HMUI::RoundedCornersDirectionExtensions {
    pub fn ClampRoundedCornersRadius(
        direction: crate::HMUI::RoundedCornersDirection,
        radius: f32,
        _cordl_size: crate::UnityEngine::Vector2,
    ) -> quest_hook::libil2cpp::Result<f32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            crate::HMUI::RoundedCornersDirection,
                            f32,
                            crate::UnityEngine::Vector2,
                        ), (), f32, 3usize>("ClampRoundedCornersRadius")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ClampRoundedCornersRadius",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: f32 =
            unsafe { cordl_method_info.invoke_unchecked((), (direction, radius, _cordl_size))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetRoundedCornersMask(
        direction: crate::HMUI::RoundedCornersDirection,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector4> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (crate::HMUI::RoundedCornersDirection),
                            (),
                            crate::UnityEngine::Vector4,
                            1usize,
                        >("GetRoundedCornersMask")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetRoundedCornersMask", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Vector4 =
            unsafe { cordl_method_info.invoke_unchecked((), (direction))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_HMUI+RoundedCornersDirectionExtensions")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::HMUI::RoundedCornersDirectionExtensions {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_HMUI+RoundedCornersDirectionExtensions")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::HMUI::RoundedCornersDirectionExtensions {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
