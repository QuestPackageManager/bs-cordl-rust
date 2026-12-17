#[cfg(feature = "cordl_class_AutoRecord")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AutoRecord {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
}
#[cfg(feature = "cordl_class_AutoRecord")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::AutoRecord {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "AutoRecord";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "AutoRecord")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "AutoRecord"))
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
#[cfg(feature = "AutoRecord")]
impl std::ops::Deref for crate::GlobalNamespace::AutoRecord {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "AutoRecord")]
impl std::ops::DerefMut for crate::GlobalNamespace::AutoRecord {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "AutoRecord")]
impl crate::GlobalNamespace::AutoRecord {
    #[cfg(feature = "AutoRecord+Beatmap")]
    pub type Beatmap = crate::GlobalNamespace::AutoRecord_Beatmap;
    pub fn AddNoteHandFrames(
        note: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::NoteData>,
        noteLineCount: i32,
        cutStart: f32,
        cutEnd: f32,
        trackOrientation: crate::UnityEngine::Quaternion,
        handFrames: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<
                    crate::System::Collections::Generic::List_1<
                        crate::BeatSaber::RecPlay::PoseFrame,
                    >,
                >,
            >,
        >,
        lastCutDirections: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::GlobalNamespace::NoteCutDirection>,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::NoteData>,
                            i32,
                            f32,
                            f32,
                            crate::UnityEngine::Quaternion,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    quest_hook::libil2cpp::Gc<
                                        crate::System::Collections::Generic::List_1<
                                            crate::BeatSaber::RecPlay::PoseFrame,
                                        >,
                                    >,
                                >,
                            >,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    crate::GlobalNamespace::NoteCutDirection,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 7usize>(
                            "AddNoteHandFrames"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddNoteHandFrames",
                                7usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    note,
                    noteLineCount,
                    cutStart,
                    cutEnd,
                    trackOrientation,
                    handFrames,
                    lastCutDirections,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn AddSliderHandFrames(
        slider: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::SliderData>,
        noteLineCount: i32,
        cutStart: f32,
        cutEnd: f32,
        trackOrientation: crate::UnityEngine::Quaternion,
        handFrames: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<
                quest_hook::libil2cpp::Gc<
                    crate::System::Collections::Generic::List_1<
                        crate::BeatSaber::RecPlay::PoseFrame,
                    >,
                >,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::SliderData>,
                            i32,
                            f32,
                            f32,
                            crate::UnityEngine::Quaternion,
                            quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppArray<
                                    quest_hook::libil2cpp::Gc<
                                        crate::System::Collections::Generic::List_1<
                                            crate::BeatSaber::RecPlay::PoseFrame,
                                        >,
                                    >,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 6usize>(
                            "AddSliderHandFrames"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "AddSliderHandFrames",
                                6usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                (),
                (
                    slider,
                    noteLineCount,
                    cutStart,
                    cutEnd,
                    trackOrientation,
                    handFrames,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn CreatePlayerPoseFrames(
        beatmap: quest_hook::libil2cpp::ByRef<crate::GlobalNamespace::AutoRecord_Beatmap>,
    ) -> quest_hook::libil2cpp::Result<crate::BeatSaber::RecPlay::PlayerPoseFrames> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                        <Self as quest_hook::libil2cpp::Type>::class()
                            .find_static_method::<(quest_hook::libil2cpp::ByRef<
                                crate::GlobalNamespace::AutoRecord_Beatmap,
                            >), (), crate::BeatSaber::RecPlay::PlayerPoseFrames, 1usize>(
                                "CreatePlayerPoseFrames",
                            )
                            .unwrap_or_else(|e| {
                                panic!(
                                    "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                    <Self as quest_hook::libil2cpp::Type>::class(),
                                    "CreatePlayerPoseFrames",
                                    1usize
                                )
                            });
                    __cordl_base_method
                })
            };
        let __cordl_ret: crate::BeatSaber::RecPlay::PlayerPoseFrames =
            unsafe { cordl_method_info.invoke_unchecked((), (beatmap))? };
        Ok(__cordl_ret.into())
    }
    pub fn LocateCutPosition(
        lineCount: i32,
        line: i32,
        layer: crate::GlobalNamespace::NoteLineLayer,
    ) -> quest_hook::libil2cpp::Result<crate::UnityEngine::Vector3> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (i32, i32, crate::GlobalNamespace::NoteLineLayer),
                            (),
                            crate::UnityEngine::Vector3,
                            3usize,
                        >("LocateCutPosition")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "LocateCutPosition", 3usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: crate::UnityEngine::Vector3 =
            unsafe { cordl_method_info.invoke_unchecked((), (lineCount, line, layer))? };
        Ok(__cordl_ret.into())
    }
    pub fn _CreatePlayerPoseFrames_g__FixFrames_1_0(
        frames: quest_hook::libil2cpp::Gc<
            quest_hook::libil2cpp::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>,
        >,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<(quest_hook::libil2cpp::Gc<
                            quest_hook::libil2cpp::Il2CppArray<
                                crate::BeatSaber::RecPlay::PoseFrame,
                            >,
                        >), (), i32, 1usize>(
                            "<CreatePlayerPoseFrames>g__FixFrames|1_0"
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "<CreatePlayerPoseFrames>g__FixFrames|1_0",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked((), (frames))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_AutoRecord")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::AutoRecord {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_AutoRecord")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::AutoRecord {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_AutoRecord+Beatmap")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct AutoRecord_Beatmap {
    pub beatsPerMinute: f32,
    pub noteLineCount: i32,
    pub items: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapDataItem>,
        >,
    >,
}
#[cfg(feature = "cordl_class_AutoRecord+Beatmap")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::AutoRecord_Beatmap {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "AutoRecord/Beatmap";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "AutoRecord/Beatmap")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "AutoRecord/Beatmap"))
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_AutoRecord+Beatmap")]
unsafe impl quest_hook::libil2cpp::Argument for crate::GlobalNamespace::AutoRecord_Beatmap {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_AutoRecord+Beatmap")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::GlobalNamespace::AutoRecord_Beatmap {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_AutoRecord+Beatmap")]
unsafe impl quest_hook::libil2cpp::Returned for crate::GlobalNamespace::AutoRecord_Beatmap {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_AutoRecord+Beatmap")]
unsafe impl quest_hook::libil2cpp::Return for crate::GlobalNamespace::AutoRecord_Beatmap {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
#[cfg(feature = "cordl_class_AutoRecord+Beatmap")]
unsafe impl quest_hook::libil2cpp::ThisArgument for crate::GlobalNamespace::AutoRecord_Beatmap {
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "AutoRecord+Beatmap")]
impl crate::GlobalNamespace::AutoRecord_Beatmap {}
