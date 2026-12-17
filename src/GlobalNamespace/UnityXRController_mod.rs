#[cfg(feature = "cordl_class_UnityXRController")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct UnityXRController {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub positionAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
    pub rotationAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
    pub thumbstickAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
    pub triggerAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
    pub node: crate::UnityEngine::XR::XRNode,
    pub _hapticsHandler_k__BackingField:
        quest_hook::libil2cpp::Gc<crate::BeatSaber::Haptics::IHapticImpulseTransmitter>,
    pub _manufacturer_k__BackingField: crate::GlobalNamespace::VRControllerManufacturer,
    pub _device: crate::UnityEngine::XR::InputDevice,
}
#[cfg(feature = "cordl_class_UnityXRController")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::UnityXRController {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "UnityXRController";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "UnityXRController")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "UnityXRController"))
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
#[cfg(feature = "UnityXRController")]
impl std::ops::Deref for crate::GlobalNamespace::UnityXRController {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityXRController")]
impl std::ops::DerefMut for crate::GlobalNamespace::UnityXRController {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityXRController")]
impl crate::GlobalNamespace::UnityXRController {
    pub fn New(
        node: crate::UnityEngine::XR::XRNode,
        positionAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
        rotationAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
        thumbstickAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
        triggerAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        crate::UnityEngine::XR::XRNode,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
                        quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
                    ), (), (), 5usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(
                &mut *__cordl_object,
                (
                    node,
                    positionAction,
                    rotationAction,
                    thumbstickAction,
                    triggerAction,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn ResetController(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "ResetController",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "ResetController",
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
    pub fn SetupController(
        &mut self,
        device: crate::UnityEngine::XR::InputDevice,
        coroutineRunner: quest_hook::libil2cpp::Gc<crate::UnityEngine::MonoBehaviour>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::UnityEngine::XR::InputDevice,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::MonoBehaviour>,
                        ), (), bool, 2usize>("SetupController")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "SetupController",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool =
            unsafe { cordl_method_info.invoke_unchecked(self, (device, coroutineRunner))? };
        Ok(__cordl_ret.into())
    }
    pub fn TryToUpdateManufacturerName(
        &mut self,
        device: crate::UnityEngine::XR::InputDevice,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(crate::UnityEngine::XR::InputDevice), (), bool, 1usize>(
                            "TryToUpdateManufacturerName",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "TryToUpdateManufacturerName",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (device))? };
        Ok(__cordl_ret.into())
    }
    pub fn UpdateHapticsHandler(
        &mut self,
        coroutineRunner: quest_hook::libil2cpp::Gc<crate::UnityEngine::MonoBehaviour>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::UnityEngine::MonoBehaviour,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("UpdateHapticsHandler")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "UpdateHapticsHandler", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (coroutineRunner))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        node: crate::UnityEngine::XR::XRNode,
        positionAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
        rotationAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
        thumbstickAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
        triggerAction: quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::UnityEngine::XR::XRNode,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::InputSystem::InputAction>,
                        ), (), quest_hook::libil2cpp::Void, 5usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                5usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    node,
                    positionAction,
                    rotationAction,
                    thumbstickAction,
                    triggerAction,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_hapticsHandler(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::BeatSaber::Haptics::IHapticImpulseTransmitter>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::BeatSaber::Haptics::IHapticImpulseTransmitter,
                        >, 0usize>("get_hapticsHandler")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_hapticsHandler",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Haptics::IHapticImpulseTransmitter,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_hasValidPosition(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), bool, 0usize>("get_hasValidPosition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "get_hasValidPosition",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_manufacturer(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::GlobalNamespace::VRControllerManufacturer> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            crate::GlobalNamespace::VRControllerManufacturer,
                            0usize,
                        >("get_manufacturer")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_manufacturer", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::GlobalNamespace::VRControllerManufacturer =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn set_hapticsHandler(
        &mut self,
        value: quest_hook::libil2cpp::Gc<crate::BeatSaber::Haptics::IHapticImpulseTransmitter>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::BeatSaber::Haptics::IHapticImpulseTransmitter,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(
                            "set_hapticsHandler"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "set_hapticsHandler",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn set_manufacturer(
        &mut self,
        value: crate::GlobalNamespace::VRControllerManufacturer,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::GlobalNamespace::VRControllerManufacturer),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("set_manufacturer")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "set_manufacturer", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_UnityXRController")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::UnityXRController {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityXRController")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::UnityXRController {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
