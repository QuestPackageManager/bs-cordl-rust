#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BeatmapAttempt {
    __cordl_parent: crate::BeatSaber::Analytics::Gameplay::EventSenders::EventSenderBase,
    pub _eventsBuilderFactory:
        quest_hook::libil2cpp::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>,
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BeatmapAttempt
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.Analytics.Gameplay.EventSenders";
    const CLASS_NAME: &'static str = "BeatmapAttempt";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BeatSaber.Analytics.Gameplay.EventSenders",
                "BeatmapAttempt",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BeatSaber.Analytics.Gameplay.EventSenders", "BeatmapAttempt"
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
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
impl std::ops::Deref for crate::BeatSaber::Analytics::Gameplay::EventSenders::BeatmapAttempt {
    type Target = crate::BeatSaber::Analytics::Gameplay::EventSenders::EventSenderBase;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
impl std::ops::DerefMut for crate::BeatSaber::Analytics::Gameplay::EventSenders::BeatmapAttempt {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
impl crate::BeatSaber::Analytics::Gameplay::EventSenders::BeatmapAttempt {
    pub fn GetBuilderForBeatmapAttempt(
        &mut self,
        eventData: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData,
                            >),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventsBuilder,
                            >,
                            1usize,
                        >("GetBuilderForBeatmapAttempt")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetBuilderForBeatmapAttempt", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventsBuilder,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (eventData))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        analyticsManager: quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        eventsBuilderFactory: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
                        quest_hook::libil2cpp::Gc<
                            crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory,
                        >,
                    ), (), (), 2usize>(".ctor")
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
                (analyticsManager, eventsBuilderFactory),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn NewEventsBuilder(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilder>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Gc<
                            crate::BeatSaber::Analytics::Gameplay::EventsBuilder,
                        >, 0usize>("NewEventsBuilder")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "NewEventsBuilder",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventsBuilder,
        > = unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn SendAbortedLevel(
        &mut self,
        levelData: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData,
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
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("SendAbortedLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SendAbortedLevel", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (levelData))? };
        Ok(__cordl_ret.into())
    }
    pub fn SendFinishedLevel(
        &mut self,
        eventData: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData,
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
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapAttemptEventData,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("SendFinishedLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SendFinishedLevel", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (eventData))? };
        Ok(__cordl_ret.into())
    }
    pub fn SendStartedLevel(
        &mut self,
        levelData: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData,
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
                                crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData,
                            >),
                            (),
                            quest_hook::libil2cpp::Void,
                            1usize,
                        >("SendStartedLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SendStartedLevel", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (levelData))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        analyticsManager: quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        eventsBuilderFactory: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
                            quest_hook::libil2cpp::Gc<
                                crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 2usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(self, (analyticsManager, eventsBuilderFactory))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BeatmapAttempt
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BeatmapAttempt
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
impl AsRef<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender>
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BeatmapAttempt
{
    fn as_ref(
        &self,
    ) -> &crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BeatmapAttempt")]
impl AsMut<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender>
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BeatmapAttempt
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::BeatSaber::Analytics::Gameplay::EventSenders::IBeatmapAttemptEventSender {
        unsafe { std::mem::transmute(self) }
    }
}
