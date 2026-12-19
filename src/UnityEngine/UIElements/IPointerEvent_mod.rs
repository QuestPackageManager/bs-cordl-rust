#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerEvent")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[repr(C)]
pub struct IPointerEvent {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerEvent")]
unsafe impl quest_hook::libil2cpp::Type for crate::UnityEngine::UIElements::IPointerEvent {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "UnityEngine.UIElements";
    const CLASS_NAME: &'static str = "IPointerEvent";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("UnityEngine.UIElements", "IPointerEvent")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "UnityEngine.UIElements", "IPointerEvent"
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
#[cfg(feature = "UnityEngine+UIElements+IPointerEvent")]
impl std::ops::Deref for crate::UnityEngine::UIElements::IPointerEvent {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+IPointerEvent")]
impl std::ops::DerefMut for crate::UnityEngine::UIElements::IPointerEvent {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "UnityEngine+UIElements+IPointerEvent")]
impl crate::UnityEngine::UIElements::IPointerEvent {
    pub fn get_actionKey(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 24u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    24u16, "get_actionKey"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_altKey(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 23u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    23u16, "get_altKey"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_altitudeAngle(&mut self) -> quest_hook::libil2cpp::Result<f32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 12u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    12u16, "get_altitudeAngle"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_azimuthAngle(&mut self) -> quest_hook::libil2cpp::Result<f32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 13u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    13u16, "get_azimuthAngle"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_button(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 3u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    3u16, "get_button"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_clickCount(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 9u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    9u16, "get_clickCount"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_commandKey(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 22u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    22u16, "get_commandKey"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_ctrlKey(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 21u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    21u16, "get_ctrlKey"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_deltaPosition(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 7u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    7u16, "get_deltaPosition"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_deltaTime(&mut self) -> quest_hook::libil2cpp::Result<f32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 8u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    8u16, "get_deltaTime"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_isPrimary(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 2u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    2u16, "get_isPrimary"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_localPosition(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 6u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    6u16, "get_localPosition"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_modifiers(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::EventModifiers> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 19u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    19u16, "get_modifiers"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::UnityEngine::EventModifiers =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_penStatus(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::PenStatus> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 16u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    16u16, "get_penStatus"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::UnityEngine::PenStatus =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_pointerId(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 0u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    0u16, "get_pointerId"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_pointerType(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>>
    {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 1u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    1u16, "get_pointerType"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_position(&mut self) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 5u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    5u16, "get_position"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_pressedButtons(&mut self) -> quest_hook::libil2cpp::Result<i32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 4u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    4u16, "get_pressedButtons"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_pressure(&mut self) -> quest_hook::libil2cpp::Result<f32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 10u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    10u16, "get_pressure"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_radius(&mut self) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector2> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 17u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    17u16, "get_radius"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::UnityEngine::Vector2 =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_radiusVariance(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector2> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 18u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    18u16, "get_radiusVariance"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::UnityEngine::Vector2 =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_shiftKey(&mut self) -> quest_hook::libil2cpp::Result<bool> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 20u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    20u16, "get_shiftKey"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_tangentialPressure(&mut self) -> quest_hook::libil2cpp::Result<f32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 11u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    11u16, "get_tangentialPressure"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_tilt(&mut self) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector2> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 15u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    15u16, "get_tilt"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: crate::UnityEngine::Vector2 =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_twist(&mut self) -> quest_hook::libil2cpp::Result<f32> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 14u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    14u16, "get_twist"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: f32 = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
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
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerEvent")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::UIElements::IPointerEvent {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerEvent")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::UnityEngine::UIElements::IPointerEvent {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
