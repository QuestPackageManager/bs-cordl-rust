#[cfg(feature = "cordl_class_LevelCompletionResultsBase")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct LevelCompletionResultsBase {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
    pub levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
    pub startSongTime: f32,
    pub endSongTime: f32,
    pub energy: f32,
    pub gameplayModifierMask: i32,
    pub rank: crate::GlobalNamespace::RankModel_Rank,
    pub fullCombo: bool,
    pub score: crate::GlobalNamespace::LevelScore,
    pub maxCombo: i32,
    pub goodCutsCount: i32,
    pub badCutsCount: i32,
    pub missedCutsCount: i32,
    pub bombCutsCount: i32,
    pub obstacleHitsCount: i32,
}
#[cfg(feature = "cordl_class_LevelCompletionResultsBase")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::LevelCompletionResultsBase {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LevelCompletionResultsBase";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "LevelCompletionResultsBase")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "LevelCompletionResultsBase")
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
#[cfg(feature = "LevelCompletionResultsBase")]
impl std::ops::Deref for crate::GlobalNamespace::LevelCompletionResultsBase {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "LevelCompletionResultsBase")]
impl std::ops::DerefMut for crate::GlobalNamespace::LevelCompletionResultsBase {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "LevelCompletionResultsBase")]
impl crate::GlobalNamespace::LevelCompletionResultsBase {
    #[cfg(feature = "LevelCompletionResultsBase+LevelEndAction")]
    pub type LevelEndAction = crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction;
    #[cfg(feature = "LevelCompletionResultsBase+LevelEndStateType")]
    pub type LevelEndStateType =
        crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType;
    pub fn New_0() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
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
    pub fn New_LevelCompletionResultsBase_LevelEndStateType_LevelCompletionResultsBase_LevelEndAction_f32_f32_f32_i32_RankModel_Rank__cordl_bool_LevelScore_i32_i32_i32_i32_i32_i32_1(
        levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
        levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
        startSongTime: f32,
        endSongTime: f32,
        energy: f32,
        gameplayModifierMask: i32,
        rank: crate::GlobalNamespace::RankModel_Rank,
        fullCombo: bool,
        score: crate::GlobalNamespace::LevelScore,
        maxCombo: i32,
        goodCutsCount: i32,
        badCutsCount: i32,
        missedCutsCount: i32,
        bombCutsCount: i32,
        obstacleHitsCount: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
                        crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
                        f32,
                        f32,
                        f32,
                        i32,
                        crate::GlobalNamespace::RankModel_Rank,
                        bool,
                        crate::GlobalNamespace::LevelScore,
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                    ), (), (), 15usize>(".ctor")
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
                    levelEndStateType,
                    levelEndAction,
                    startSongTime,
                    endSongTime,
                    energy,
                    gameplayModifierMask,
                    rank,
                    fullCombo,
                    score,
                    maxCombo,
                    goodCutsCount,
                    badCutsCount,
                    missedCutsCount,
                    bombCutsCount,
                    obstacleHitsCount,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor_0(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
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
    pub fn _ctor_LevelCompletionResultsBase_LevelEndStateType_LevelCompletionResultsBase_LevelEndAction_f32_f32_f32_i32_RankModel_Rank__cordl_bool_LevelScore_i32_i32_i32_i32_i32_i32_1(
        &mut self,
        levelEndStateType: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
        levelEndAction: crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
        startSongTime: f32,
        endSongTime: f32,
        energy: f32,
        gameplayModifierMask: i32,
        rank: crate::GlobalNamespace::RankModel_Rank,
        fullCombo: bool,
        score: crate::GlobalNamespace::LevelScore,
        maxCombo: i32,
        goodCutsCount: i32,
        badCutsCount: i32,
        missedCutsCount: i32,
        bombCutsCount: i32,
        obstacleHitsCount: i32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType,
                            crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction,
                            f32,
                            f32,
                            f32,
                            i32,
                            crate::GlobalNamespace::RankModel_Rank,
                            bool,
                            crate::GlobalNamespace::LevelScore,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                            i32,
                        ), (), quest_hook::libil2cpp::Void, 15usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                15usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    levelEndStateType,
                    levelEndAction,
                    startSongTime,
                    endSongTime,
                    energy,
                    gameplayModifierMask,
                    rank,
                    fullCombo,
                    score,
                    maxCombo,
                    goodCutsCount,
                    badCutsCount,
                    missedCutsCount,
                    bombCutsCount,
                    obstacleHitsCount,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResultsBase")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LevelCompletionResultsBase
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResultsBase")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::LevelCompletionResultsBase
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndAction")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum LevelCompletionResultsBase_LevelEndAction {
    #[cfg_attr(feature = "derive_Default", default)]
    None = 0i32,
    Quit = 1i32,
    Restart = 2i32,
}
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndAction")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LevelCompletionResultsBase/LevelEndAction";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "LevelCompletionResultsBase/LevelEndAction",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "LevelCompletionResultsBase/LevelEndAction"
                )
            })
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndAction")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction
{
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndAction")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction
{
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndAction")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction
{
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndAction")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndAction
{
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndStateType")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum LevelCompletionResultsBase_LevelEndStateType {
    #[cfg_attr(feature = "derive_Default", default)]
    Cleared = 1i32,
    Failed = 2i32,
    Incomplete = 0i32,
}
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndStateType")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType
{
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "LevelCompletionResultsBase/LevelEndStateType";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "",
                "LevelCompletionResultsBase/LevelEndStateType",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "", "LevelCompletionResultsBase/LevelEndStateType"
                )
            })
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndStateType")]
unsafe impl quest_hook::libil2cpp::Argument
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType
{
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndStateType")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType
{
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndStateType")]
unsafe impl quest_hook::libil2cpp::Returned
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType
{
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
#[cfg(feature = "cordl_class_LevelCompletionResultsBase+LevelEndStateType")]
unsafe impl quest_hook::libil2cpp::Return
    for crate::GlobalNamespace::LevelCompletionResultsBase_LevelEndStateType
{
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
