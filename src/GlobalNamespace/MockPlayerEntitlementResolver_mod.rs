#[cfg(feature = "cordl_class_MockPlayerEntitlementResolver")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct MockPlayerEntitlementResolver {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _settings: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MockPlayerSettings>,
    pub _beatmapLevelsModel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
    pub _entitlementModel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEntitlementModel>,
}
#[cfg(feature = "cordl_class_MockPlayerEntitlementResolver")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::MockPlayerEntitlementResolver {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "MockPlayerEntitlementResolver";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "MockPlayerEntitlementResolver")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "MockPlayerEntitlementResolver")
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
#[cfg(feature = "MockPlayerEntitlementResolver")]
impl std::ops::Deref for crate::GlobalNamespace::MockPlayerEntitlementResolver {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "MockPlayerEntitlementResolver")]
impl std::ops::DerefMut for crate::GlobalNamespace::MockPlayerEntitlementResolver {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "MockPlayerEntitlementResolver")]
impl crate::GlobalNamespace::MockPlayerEntitlementResolver {
    pub fn GetLevelEntitlementStatusAsync(
        &mut self,
        levelId: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        cancellationToken: crate::System::Threading::CancellationToken,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementsStatus>,
        >,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            crate::System::Threading::CancellationToken,
                        ), (), quest_hook::libil2cpp::Gc<
                            crate::System::Threading::Tasks::Task_1<
                                crate::GlobalNamespace::EntitlementsStatus,
                            >,
                        >, 2usize>("GetLevelEntitlementStatusAsync")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "GetLevelEntitlementStatusAsync",
                                2usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::EntitlementsStatus>,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (levelId, cancellationToken))? };
        Ok(__cordl_ret.into())
    }
    pub fn IsDlcLevel(
        &mut self,
        levelId: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    ) -> quest_hook::libil2cpp::Result<bool> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (quest_hook::libil2cpp::Gc<
                                quest_hook::libil2cpp::Il2CppString,
                            >),
                            (),
                            bool,
                            1usize,
                        >("IsDlcLevel")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "IsDlcLevel", 1usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: bool = unsafe { cordl_method_info.invoke_unchecked(self, (levelId))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        settings: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MockPlayerSettings>,
        beatmapLevelsModel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
        entitlementModel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEntitlementModel>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MockPlayerSettings>,
                        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
                        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEntitlementModel>,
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
                (settings, beatmapLevelsModel, entitlementModel),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        settings: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MockPlayerSettings>,
        beatmapLevelsModel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
        entitlementModel: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEntitlementModel>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::MockPlayerSettings>,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
                            quest_hook::libil2cpp::Gc<crate::GlobalNamespace::IEntitlementModel>,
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
            cordl_method_info
                .invoke_unchecked(self, (settings, beatmapLevelsModel, entitlementModel))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_MockPlayerEntitlementResolver")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::MockPlayerEntitlementResolver
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_MockPlayerEntitlementResolver")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::MockPlayerEntitlementResolver
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "MockPlayerEntitlementResolver")]
impl AsRef<crate::GlobalNamespace::IMockPlayerEntitlementResolver>
    for crate::GlobalNamespace::MockPlayerEntitlementResolver
{
    fn as_ref(&self) -> &crate::GlobalNamespace::IMockPlayerEntitlementResolver {
        unsafe { std::mem::transmute(self) }
    }
}
#[cfg(feature = "MockPlayerEntitlementResolver")]
impl AsMut<crate::GlobalNamespace::IMockPlayerEntitlementResolver>
    for crate::GlobalNamespace::MockPlayerEntitlementResolver
{
    fn as_mut(&mut self) -> &mut crate::GlobalNamespace::IMockPlayerEntitlementResolver {
        unsafe { std::mem::transmute(self) }
    }
}
