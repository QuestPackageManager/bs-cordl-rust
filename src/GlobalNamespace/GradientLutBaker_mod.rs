#[cfg(feature = "cordl_class_GradientLutBaker")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GradientLutBaker {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_GradientLutBaker")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::GradientLutBaker {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "GradientLutBaker";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "GradientLutBaker")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "GradientLutBaker"))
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
#[cfg(feature = "GradientLutBaker")]
impl std::ops::Deref for crate::GlobalNamespace::GradientLutBaker {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "GradientLutBaker")]
impl std::ops::DerefMut for crate::GlobalNamespace::GradientLutBaker {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "GradientLutBaker")]
impl crate::GlobalNamespace::GradientLutBaker {
    pub fn BakeLut(
        gradient: quest_hook::libil2cpp::Gc<crate::UnityEngine::Gradient>,
        width: i32,
        filterMode: crate::UnityEngine::FilterMode,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>>
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::UnityEngine::Gradient>,
                            i32,
                            crate::UnityEngine::FilterMode,
                        ), (), quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D>, 3usize>(
                            "BakeLut",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BakeLut",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::UnityEngine::Texture2D> =
            unsafe { cordl_method_info.invoke_unchecked((), (gradient, width, filterMode))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_GradientLutBaker")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::GradientLutBaker {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GradientLutBaker")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::GradientLutBaker {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
