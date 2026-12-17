#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+MockFeatureFlagService")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct MockFeatureFlagService {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _enabledFeatures: quest_hook::libil2cpp::Gc<
        crate::System::Collections::Generic::Dictionary_2<
            crate::BeatSaber::FeatureFlags::Feature,
            bool,
        >,
    >,
}
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+MockFeatureFlagService")]
unsafe impl quest_hook::libil2cpp::Type for crate::BeatSaber::FeatureFlags::MockFeatureFlagService {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.FeatureFlags";
    const CLASS_NAME: &'static str = "MockFeatureFlagService";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BeatSaber.FeatureFlags",
                "MockFeatureFlagService",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BeatSaber.FeatureFlags", "MockFeatureFlagService"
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
#[cfg(feature = "BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl std::ops::Deref for crate::BeatSaber::FeatureFlags::MockFeatureFlagService {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl std::ops::DerefMut for crate::BeatSaber::FeatureFlags::MockFeatureFlagService {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl crate::BeatSaber::FeatureFlags::MockFeatureFlagService {
    pub fn Initialize(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Initialize")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Initialize",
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
    pub fn IsFeatureEnabled(
        &mut self,
        feature: crate::BeatSaber::FeatureFlags::Feature,
    ) -> quest_hook::libil2cpp::Result<crate::System::Nullable_1<bool>> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::BeatSaber::FeatureFlags::Feature),
                            (),
                            crate::System::Nullable_1<bool>,
                            1usize,
                        >("IsFeatureEnabled")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "IsFeatureEnabled", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::System::Nullable_1<bool> =
            unsafe { cordl_method_info.invoke_unchecked(self, (feature))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsFeatureEnabledAsync(
        &mut self,
        feature: crate::BeatSaber::FeatureFlags::Feature,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task_1<bool>>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::BeatSaber::FeatureFlags::Feature),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Threading::Tasks::Task_1<bool>,
                            >,
                            1usize,
                        >("IsFeatureEnabledAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "IsFeatureEnabledAsync", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task_1<bool>> =
            unsafe { cordl_method_info.invoke_unchecked(self, (feature))? };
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
    pub fn SetFeatureEnabled(
        &mut self,
        feature: crate::BeatSaber::FeatureFlags::Feature,
        enabled: bool,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (crate::BeatSaber::FeatureFlags::Feature, bool),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("SetFeatureEnabled")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SetFeatureEnabled", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (feature, enabled))? };
        Ok(__cordl_ret.into())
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
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::FeatureFlags::MockFeatureFlagService
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::FeatureFlags::MockFeatureFlagService
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl AsRef<crate::BeatSaber::FeatureFlags::IFeatureFlagService>
    for crate::BeatSaber::FeatureFlags::MockFeatureFlagService
{
    fn as_ref(&self) -> &crate::BeatSaber::FeatureFlags::IFeatureFlagService {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl AsMut<crate::BeatSaber::FeatureFlags::IFeatureFlagService>
    for crate::BeatSaber::FeatureFlags::MockFeatureFlagService
{
    fn as_mut(&mut self) -> &mut crate::BeatSaber::FeatureFlags::IFeatureFlagService {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl AsRef<crate::Zenject::IInitializable>
    for crate::BeatSaber::FeatureFlags::MockFeatureFlagService
{
    fn as_ref(&self) -> &crate::Zenject::IInitializable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+FeatureFlags+MockFeatureFlagService")]
impl AsMut<crate::Zenject::IInitializable>
    for crate::BeatSaber::FeatureFlags::MockFeatureFlagService
{
    fn as_mut(&mut self) -> &mut crate::Zenject::IInitializable {
        unsafe { std::mem::transmute(self) }
    }
}
