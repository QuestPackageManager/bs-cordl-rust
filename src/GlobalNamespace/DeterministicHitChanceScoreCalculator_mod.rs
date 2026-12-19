#[cfg(feature = "cordl_class_DeterministicHitChanceScoreCalculator")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct DeterministicHitChanceScoreCalculator {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _hitChance: f32,
    pub _chanceAggregated: f32,
}
#[cfg(feature = "cordl_class_DeterministicHitChanceScoreCalculator")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::GlobalNamespace::DeterministicHitChanceScoreCalculator
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "DeterministicHitChanceScoreCalculator";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "DeterministicHitChanceScoreCalculator")
                .unwrap_or_else(|| {
                    panic!(
                        "Class {}.{} not found",
                        "", "DeterministicHitChanceScoreCalculator"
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
#[cfg(feature = "DeterministicHitChanceScoreCalculator")]
impl std::ops::Deref for crate::GlobalNamespace::DeterministicHitChanceScoreCalculator {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "DeterministicHitChanceScoreCalculator")]
impl std::ops::DerefMut for crate::GlobalNamespace::DeterministicHitChanceScoreCalculator {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "DeterministicHitChanceScoreCalculator")]
impl crate::GlobalNamespace::DeterministicHitChanceScoreCalculator {
    pub const kScorePerHit: i32 = 105i32;
    pub fn GetScoreForNote(
        &mut self,
        noteData: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MockNoteData>,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                crate::GlobalNamespace::MockNoteData,
                            >),
                            (),
                            i32,
                            1usize,
                        >("GetScoreForNote")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "GetScoreForNote", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: i32 = unsafe { cordl_method_info.invoke_unchecked(self, (noteData))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(hitChance: f32) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(f32), (), (), 1usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (hitChance))? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        hitChance: f32,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(f32), (), quest_hook::libil2cpp::Void, 1usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, (hitChance))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_DeterministicHitChanceScoreCalculator")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::DeterministicHitChanceScoreCalculator
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_DeterministicHitChanceScoreCalculator")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::DeterministicHitChanceScoreCalculator
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "DeterministicHitChanceScoreCalculator")]
impl AsRef<crate::GlobalNamespace::IMockPlayerScoreCalculator>
    for crate::GlobalNamespace::DeterministicHitChanceScoreCalculator
{
    fn as_ref(&self) -> &crate::GlobalNamespace::IMockPlayerScoreCalculator {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "DeterministicHitChanceScoreCalculator")]
impl AsMut<crate::GlobalNamespace::IMockPlayerScoreCalculator>
    for crate::GlobalNamespace::DeterministicHitChanceScoreCalculator
{
    fn as_mut(&mut self) -> &mut crate::GlobalNamespace::IMockPlayerScoreCalculator {
        unsafe { std::mem::transmute(self) }
    }
}
