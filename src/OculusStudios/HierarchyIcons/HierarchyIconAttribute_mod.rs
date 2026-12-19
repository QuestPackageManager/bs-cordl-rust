#[cfg(feature = "cordl_class_OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct HierarchyIconAttribute {
    __cordl_parent: crate::System::Attribute,
    pub gameObjectTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub gameObjectIconPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub gameObjectIconTint: crate::UnityEngine::Color,
    pub parentTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub parentIconPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub parentIconTint: crate::UnityEngine::Color,
}
#[cfg(feature = "cordl_class_OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::OculusStudios::HierarchyIcons::HierarchyIconAttribute
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "OculusStudios.HierarchyIcons";
    const CLASS_NAME: &'static str = "HierarchyIconAttribute";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "OculusStudios.HierarchyIcons",
                "HierarchyIconAttribute",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "OculusStudios.HierarchyIcons", "HierarchyIconAttribute"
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
#[cfg(feature = "OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
impl std::ops::Deref for crate::OculusStudios::HierarchyIcons::HierarchyIconAttribute {
    type Target = crate::System::Attribute;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
impl std::ops::DerefMut for crate::OculusStudios::HierarchyIcons::HierarchyIconAttribute {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
impl crate::OculusStudios::HierarchyIcons::HierarchyIconAttribute {
    pub fn New_Icon_Icon1(
        gameObjectTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        gameObjectIconPath: crate::OculusStudios::HierarchyIcons::Icon,
        gameObjectIconHex: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentIconPath: crate::OculusStudios::HierarchyIcons::Icon,
        parentIconHex: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        crate::OculusStudios::HierarchyIcons::Icon,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        crate::OculusStudios::HierarchyIcons::Icon,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                    ), (), (), 6usize>(".ctor")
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
                    gameObjectTooltip,
                    gameObjectIconPath,
                    gameObjectIconHex,
                    parentTooltip,
                    parentIconPath,
                    parentIconHex,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn New_Il2CppString_Il2CppString0(
        gameObjectTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        gameObjectIconPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        gameObjectIconHex: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentIconPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentIconHex: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                    ), (), (), 6usize>(".ctor")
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
                    gameObjectTooltip,
                    gameObjectIconPath,
                    gameObjectIconHex,
                    parentTooltip,
                    parentIconPath,
                    parentIconHex,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor_Icon_Icon1(
        &mut self,
        gameObjectTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        gameObjectIconPath: crate::OculusStudios::HierarchyIcons::Icon,
        gameObjectIconHex: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentIconPath: crate::OculusStudios::HierarchyIcons::Icon,
        parentIconHex: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            crate::OculusStudios::HierarchyIcons::Icon,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            crate::OculusStudios::HierarchyIcons::Icon,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    gameObjectTooltip,
                    gameObjectIconPath,
                    gameObjectIconHex,
                    parentTooltip,
                    parentIconPath,
                    parentIconHex,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor_Il2CppString_Il2CppString0(
        &mut self,
        gameObjectTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        gameObjectIconPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        gameObjectIconHex: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentTooltip: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentIconPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        parentIconHex: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    gameObjectTooltip,
                    gameObjectIconPath,
                    gameObjectIconHex,
                    parentTooltip,
                    parentIconPath,
                    parentIconHex,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::OculusStudios::HierarchyIcons::HierarchyIconAttribute
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_OculusStudios+HierarchyIcons+HierarchyIconAttribute")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::OculusStudios::HierarchyIcons::HierarchyIconAttribute
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
