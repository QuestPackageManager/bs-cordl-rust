#[cfg(feature = "cordl_class_VRPlatformUtils")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct VRPlatformUtils {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_VRPlatformUtils")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::VRPlatformUtils {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "VRPlatformUtils";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "VRPlatformUtils")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "VRPlatformUtils"))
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
#[cfg(feature = "VRPlatformUtils")]
impl std::ops::Deref for crate::GlobalNamespace::VRPlatformUtils {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "VRPlatformUtils")]
impl std::ops::DerefMut for crate::GlobalNamespace::VRPlatformUtils {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "VRPlatformUtils")]
impl crate::GlobalNamespace::VRPlatformUtils {
    pub const kMenuButtonLeftHand: &'static str = "OpenXRPrimaryButtonLeftHand";
    pub const kMenuButtonOculusTouch: &'static str = "MenuButtonOculusTouch";
    pub const kMenuButtonRightHand: &'static str = "OpenXRPrimaryButtonRightHand";
    pub fn GetAnyJoystickMaxAxisDefaultImplementation(
        vrPlatformHelper: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IVRPlatformHelper>,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector2> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::IVRPlatformHelper,
                            >),
                            (),
                            crate::UnityEngine::Vector2,
                            1usize,
                        >("GetAnyJoystickMaxAxisDefaultImplementation")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetAnyJoystickMaxAxisDefaultImplementation", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Vector2 =
            unsafe { cordl_method_info.invoke_unchecked((), (vrPlatformHelper))? };
        Ok(__cordl_ret.into())
    }
    pub fn GetMenuButtonDefaultImplementation() -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), bool, 0usize>(
                            "GetMenuButtonDefaultImplementation",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetMenuButtonDefaultImplementation",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
    pub fn GetMenuButtonDownDefaultImplementation() -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(), (), bool, 0usize>(
                            "GetMenuButtonDownDefaultImplementation",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetMenuButtonDownDefaultImplementation",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked((), ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_VRPlatformUtils")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::VRPlatformUtils {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_VRPlatformUtils")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::VRPlatformUtils {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
