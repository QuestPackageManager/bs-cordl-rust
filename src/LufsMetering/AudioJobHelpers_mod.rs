#[cfg(feature = "cordl_class_LufsMetering+AudioJobHelpers")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AudioJobHelpers {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_LufsMetering+AudioJobHelpers")]
unsafe impl quest_hook::libil2cpp::Type for crate::LufsMetering::AudioJobHelpers {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "LufsMetering";
    const CLASS_NAME: &'static str = "AudioJobHelpers";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("LufsMetering", "AudioJobHelpers")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "LufsMetering", "AudioJobHelpers")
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
#[cfg(feature = "LufsMetering+AudioJobHelpers")]
impl std::ops::Deref for crate::LufsMetering::AudioJobHelpers {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "LufsMetering+AudioJobHelpers")]
impl std::ops::DerefMut for crate::LufsMetering::AudioJobHelpers {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "LufsMetering+AudioJobHelpers")]
impl crate::LufsMetering::AudioJobHelpers {
    pub fn GetHighPassDeManCoefficients(
        quality: f32,
        frequency: f32,
        rate: f32,
    ) -> quest_hook::libil2cpp::Result<crate::LufsMetering::FilterCoefficients> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (f32, f32, f32),
                            (),
                            crate::LufsMetering::FilterCoefficients,
                            3usize,
                        >("GetHighPassDeManCoefficients")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetHighPassDeManCoefficients", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::LufsMetering::FilterCoefficients =
            unsafe { cordl_method_info.invoke_unchecked((), (quality, frequency, rate))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetHighShelfDeManCoefficients(
        gain: f32,
        quality: f32,
        frequency: f32,
        rate: f32,
    ) -> quest_hook::libil2cpp::Result<crate::LufsMetering::FilterCoefficients> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (f32, f32, f32, f32),
                            (),
                            crate::LufsMetering::FilterCoefficients,
                            4usize,
                        >("GetHighShelfDeManCoefficients")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetHighShelfDeManCoefficients", 4usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::LufsMetering::FilterCoefficients =
            unsafe { cordl_method_info.invoke_unchecked((), (gain, quality, frequency, rate))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_LufsMetering+AudioJobHelpers")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::LufsMetering::AudioJobHelpers {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LufsMetering+AudioJobHelpers")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::LufsMetering::AudioJobHelpers {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
