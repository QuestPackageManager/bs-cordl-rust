#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender"
)]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BlockLevelGameplayEventSender {
    __cordl_parent: crate::BeatSaber::Analytics::Gameplay::EventSenders::EventSenderBase,
    pub _eventsBuilderFactory:
        quest_hook::libil2cpp::Gc<crate::BeatSaber::Analytics::Gameplay::EventsBuilderFactory>,
}
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender"
)]
unsafe impl quest_hook::libil2cpp::Type
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BlockLevelGameplayEventSender
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "BeatSaber.Analytics.Gameplay.EventSenders";
    const CLASS_NAME: &'static str = "BlockLevelGameplayEventSender";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "BeatSaber.Analytics.Gameplay.EventSenders",
                "BlockLevelGameplayEventSender",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "BeatSaber.Analytics.Gameplay.EventSenders", "BlockLevelGameplayEventSender"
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
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender")]
impl std::ops::Deref
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BlockLevelGameplayEventSender
{
    type Target = crate::BeatSaber::Analytics::Gameplay::EventSenders::EventSenderBase;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender")]
impl std::ops::DerefMut
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BlockLevelGameplayEventSender
{
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender")]
impl crate::BeatSaber::Analytics::Gameplay::EventSenders::BlockLevelGameplayEventSender {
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
    pub fn SendBlockLevelGameplayEvent(
        &mut self,
        levelData: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData,
        >,
        blockLevelJSON: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                quest_hook::libil2cpp::Gc<
                                    crate::BeatSaber::Analytics::Gameplay::EventSenders::GameAnalyticsBeatmapLevelData,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    quest_hook::libil2cpp::Il2CppString,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            2usize,
                        >("SendBlockLevelGameplayEvent")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "SendBlockLevelGameplayEvent", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (levelData, blockLevelJSON))? };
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
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender"
)]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BlockLevelGameplayEventSender
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender"
)]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BlockLevelGameplayEventSender
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender")]
impl AsRef<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender>
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BlockLevelGameplayEventSender
{
    fn as_ref(
        &self,
    ) -> &crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "BeatSaber+Analytics+Gameplay+EventSenders+BlockLevelGameplayEventSender")]
impl AsMut<crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender>
    for crate::BeatSaber::Analytics::Gameplay::EventSenders::BlockLevelGameplayEventSender
{
    fn as_mut(
        &mut self,
    ) -> &mut crate::BeatSaber::Analytics::Gameplay::EventSenders::IBlockLevelGameplayEventSender
    {
        unsafe { std::mem::transmute(self) }
    }
}
