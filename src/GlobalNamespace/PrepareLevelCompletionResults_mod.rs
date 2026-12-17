#[cfg(feature = "cordl_class_PrepareLevelCompletionResults")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PrepareLevelCompletionResults {
    __cordl_parent: crate::UnityEngine::MonoBehaviour,
    pub _gameplayModifiersModelSO:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
    pub _saberActivityCounter:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::SaberActivityCounter>,
    pub _beatmapObjectExecutionRatingsRecorder:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapObjectExecutionRatingsRecorder>,
    pub _scoreController: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IScoreController>,
    pub _gameEnergyCounter: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameEnergyCounter>,
    pub _beatmapData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
    pub _audioTimeSyncController:
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
    pub _gameplayModifiers: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::GameplayModifiers>,
    pub _comboController: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::ComboController>,
}
#[cfg(feature = "cordl_class_PrepareLevelCompletionResults")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::PrepareLevelCompletionResults {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "PrepareLevelCompletionResults";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "PrepareLevelCompletionResults")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "PrepareLevelCompletionResults")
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
#[cfg(feature = "PrepareLevelCompletionResults")]
impl std::ops::Deref for crate::GlobalNamespace::PrepareLevelCompletionResults {
    type Target = crate::UnityEngine::MonoBehaviour;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "PrepareLevelCompletionResults")]
impl std::ops::DerefMut for crate::GlobalNamespace::PrepareLevelCompletionResults {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "PrepareLevelCompletionResults")]
impl crate::GlobalNamespace::PrepareLevelCompletionResults {
    pub fn FillLevelCompletionResults(
        &mut self,
        levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
        levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
                                crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
                            ),
                            (),
                            quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::LevelCompletionResults,
                            >,
                            2usize,
                        >("FillLevelCompletionResults")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "FillLevelCompletionResults", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::LevelCompletionResults> = unsafe {
            cordl_method_info.invoke_unchecked(self, (levelEndStateType, levelEndAction))?
        };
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
#[cfg(feature = "cordl_class_PrepareLevelCompletionResults")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::PrepareLevelCompletionResults
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_PrepareLevelCompletionResults")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::PrepareLevelCompletionResults
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
