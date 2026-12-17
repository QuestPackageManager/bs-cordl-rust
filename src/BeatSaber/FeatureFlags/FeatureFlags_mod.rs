#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureFlags")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct FeatureFlags {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _configurations: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::Dictionary_2<
            crate::BeatSaber::FeatureFlags::Feature,
            quest_hook::libil2cpp::Gc<crate::BeatSaber::FeatureFlags::FeatureConfiguration>,
        >,
    >,
}
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureFlags")]
unsafe impl quest_hook::libil2cpp::Type for crate::BeatSaber::FeatureFlags::FeatureFlags {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.FeatureFlags";
    const CLASS_NAME: &'static str = "FeatureFlags";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("BeatSaber.FeatureFlags", "FeatureFlags")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "BeatSaber.FeatureFlags", "FeatureFlags"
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
#[cfg(feature = "BeatSaber+FeatureFlags+FeatureFlags")]
impl std::ops::Deref for crate::BeatSaber::FeatureFlags::FeatureFlags {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+FeatureFlags")]
impl std::ops::DerefMut for crate::BeatSaber::FeatureFlags::FeatureFlags {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+FeatureFlags")]
impl crate::BeatSaber::FeatureFlags::FeatureFlags {
    pub fn GetConfiguration(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IReadOnlyDictionary_2<
                crate::BeatSaber::FeatureFlags::Feature,
                quest_hook::libil2cpp::Gc<crate::BeatSaber::FeatureFlags::FeatureConfiguration>,
            >,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::System::Collections::Generic::IReadOnlyDictionary_2<
                                crate::BeatSaber::FeatureFlags::Feature,
                                quest_hook::libil2cpp::Gc<
                                    crate::BeatSaber::FeatureFlags::FeatureConfiguration,
                                >,
                            >,
                        >, 0usize>("GetConfiguration")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetConfiguration",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Collections::Generic::IReadOnlyDictionary_2<
                crate::BeatSaber::FeatureFlags::Feature,
                quest_hook::libil2cpp::Gc<crate::BeatSaber::FeatureFlags::FeatureConfiguration>,
            >,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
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
}
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureFlags")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::BeatSaber::FeatureFlags::FeatureFlags {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureFlags")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::BeatSaber::FeatureFlags::FeatureFlags {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+FeatureFlags")]
impl AsRef<crate::BeatSaber::FeatureFlags::IFeatureFlags>
    for crate::BeatSaber::FeatureFlags::FeatureFlags
{
    fn as_ref(&self) -> &crate::BeatSaber::FeatureFlags::IFeatureFlags {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+FeatureFlags")]
impl AsMut<crate::BeatSaber::FeatureFlags::IFeatureFlags>
    for crate::BeatSaber::FeatureFlags::FeatureFlags
{
    fn as_mut(&mut self) -> &mut crate::BeatSaber::FeatureFlags::IFeatureFlags {
        unsafe { std::mem::transmute(self) }
    }
}
