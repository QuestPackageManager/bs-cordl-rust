#[cfg(feature = "cordl_class_BeatmapEditorSceneSetupData")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct BeatmapEditorSceneSetupData {
    __cordl_parent: crate::GlobalNamespace::SceneSetupData,
    pub goStraightToEditor: bool,
    pub projectPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub ignoreTempFolder: bool,
    pub startLevel: crate::System::Nullable_1<
        crate::System::ValueTuple_2<
            crate::GlobalNamespace::BeatmapCharacteristic,
            crate::GlobalNamespace::BeatmapDifficulty,
        >,
    >,
}
#[cfg(feature = "cordl_class_BeatmapEditorSceneSetupData")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::BeatmapEditorSceneSetupData {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "BeatmapEditorSceneSetupData";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "BeatmapEditorSceneSetupData")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "BeatmapEditorSceneSetupData")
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
#[cfg(feature = "BeatmapEditorSceneSetupData")]
impl std::ops::Deref for crate::GlobalNamespace::BeatmapEditorSceneSetupData {
    type Target = crate::GlobalNamespace::SceneSetupData;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapEditorSceneSetupData")]
impl std::ops::DerefMut for crate::GlobalNamespace::BeatmapEditorSceneSetupData {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "BeatmapEditorSceneSetupData")]
impl crate::GlobalNamespace::BeatmapEditorSceneSetupData {
    pub fn New(
        goStraightToEditor: bool,
        projectPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        ignoreTempFolder: bool,
        startLevel: crate::System::Nullable_1<
            crate::System::ValueTuple_2<
                crate::GlobalNamespace::BeatmapCharacteristic,
                crate::GlobalNamespace::BeatmapDifficulty,
            >,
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
                        bool,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        bool,
                        crate::System::Nullable_1<
                            crate::System::ValueTuple_2<
                                crate::GlobalNamespace::BeatmapCharacteristic,
                                crate::GlobalNamespace::BeatmapDifficulty,
                            >,
                        >,
                    ), (), (), 4usize>(".ctor")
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
                    goStraightToEditor,
                    projectPath,
                    ignoreTempFolder,
                    startLevel,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        goStraightToEditor: bool,
        projectPath: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        ignoreTempFolder: bool,
        startLevel: crate::System::Nullable_1<
            crate::System::ValueTuple_2<
                crate::GlobalNamespace::BeatmapCharacteristic,
                crate::GlobalNamespace::BeatmapDifficulty,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            bool,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            bool,
                            crate::System::Nullable_1<
                                crate::System::ValueTuple_2<
                                    crate::GlobalNamespace::BeatmapCharacteristic,
                                    crate::GlobalNamespace::BeatmapDifficulty,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 4usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                4usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    goStraightToEditor,
                    projectPath,
                    ignoreTempFolder,
                    startLevel,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_BeatmapEditorSceneSetupData")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::BeatmapEditorSceneSetupData
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_BeatmapEditorSceneSetupData")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::BeatmapEditorSceneSetupData
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
