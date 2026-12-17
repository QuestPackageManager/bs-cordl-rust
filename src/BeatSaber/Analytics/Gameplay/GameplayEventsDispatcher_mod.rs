#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GameplayEventsDispatcher {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _beatmapAttempt_k__BackingField: quest_hook::libil2cpp::Gc<
        crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender,
    >,
    pub _blockLevel_k__BackingField: quest_hook::libil2cpp::Gc<
        crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender,
    >,
    pub _hmdSession_k__BackingField: quest_hook::libil2cpp::Gc<
        crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender,
    >,
    pub _settingsEvents_k__BackingField: quest_hook::libil2cpp::Gc<
        crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
    >,
    pub _featureFlags:
        quest_hook::libil2cpp::Gc<crate::BeatSaber::FeatureFlags::IFeatureFlagService>,
    pub _analyticsManager: quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
    pub _initializationTask: quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task>,
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.Analytics.Gameplay";
    const CLASS_NAME: &'static str = "GameplayEventsDispatcher";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BeatSaber.Analytics.Gameplay",
                "GameplayEventsDispatcher",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BeatSaber.Analytics.Gameplay", "GameplayEventsDispatcher"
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
#[cfg(feature = "BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl std::ops::Deref for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl std::ops::DerefMut for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher {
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
    pub fn InitializeAsync(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Threading::Tasks::Task,
                            >,
                            0usize,
                        >("InitializeAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "InitializeAsync", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn InitializeInternalAsync(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::System::Threading::Tasks::Task,
                            >,
                            0usize,
                        >("InitializeInternalAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "InitializeInternalAsync", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task> =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        featureFlags: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::FeatureFlags::IFeatureFlagService,
        >,
        analyticsManager: quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        appId: u64,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<
                            crate::BeatSaber::FeatureFlags::IFeatureFlagService,
                        >,
                        quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
                        u64,
                    ), (), (), 3usize>(".ctor")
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
                (featureFlags, analyticsManager, appId),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        featureFlags: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::FeatureFlags::IFeatureFlagService,
        >,
        analyticsManager: quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        appId: u64,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::FeatureFlags::IFeatureFlagService,
                            >,
                            quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
                            u64,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (featureFlags, analyticsManager, appId))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn get_beatmapAttempt(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender,
                            >,
                            0usize,
                        >("get_beatmapAttempt")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_beatmapAttempt", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_blockLevel(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender,
                            >,
                            0usize,
                        >("get_blockLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_blockLevel", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_hmdSession(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender,
                            >,
                            0usize,
                        >("get_hmdSession")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_hmdSession", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn get_settingsEvents(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
                            >,
                            0usize,
                        >("get_settingsEvents")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "get_settingsEvents", 0usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn set_beatmapAttempt(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("set_beatmapAttempt")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "set_beatmapAttempt", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn set_blockLevel(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("set_blockLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "set_blockLevel", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn set_hmdSession(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::IHMDSessionEventSender,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("set_hmdSession")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "set_hmdSession", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (value))? };
        Ok(__cordl_ret.into())
    }
    pub fn set_settingsEvents(
        &mut self,
        value: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("set_settingsEvents")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "set_settingsEvents", 1usize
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
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl AsRef<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>
    for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher
{
    fn as_ref(&self) -> &crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl AsMut<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>
    for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher
{
    fn as_mut(&mut self) -> &mut crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl AsRef<crate::Zenject::IInitializable>
    for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher
{
    fn as_ref(&self) -> &crate::Zenject::IInitializable {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
impl AsMut<crate::Zenject::IInitializable>
    for crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher
{
    fn as_mut(&mut self) -> &mut crate::Zenject::IInitializable {
        unsafe { std::mem::transmute(self) }
    }
}
