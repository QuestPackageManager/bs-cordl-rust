#[cfg(feature = "cordl_class_PlatformInstaller")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PlatformInstaller {
    __cordl_parent: crate::Zenject::Installer_2<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlatformInstaller>,
    >,
    pub _arguments: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>,
}
#[cfg(feature = "cordl_class_PlatformInstaller")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::PlatformInstaller {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "PlatformInstaller";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "PlatformInstaller")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "PlatformInstaller"))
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
#[cfg(feature = "PlatformInstaller")]
impl std::ops::Deref for crate::GlobalNamespace::PlatformInstaller {
    type Target = crate::Zenject::Installer_2<
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>,
        quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlatformInstaller>,
    >;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "PlatformInstaller")]
impl std::ops::DerefMut for crate::GlobalNamespace::PlatformInstaller {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "PlatformInstaller")]
impl crate::GlobalNamespace::PlatformInstaller {
    #[cfg(feature = "PlatformInstaller+Arguments")]
    pub type Arguments = crate::GlobalNamespace::PlatformInstaller_Arguments;
    pub fn BindAdditionalContentModel(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "BindAdditionalContentModel",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BindAdditionalContentModel",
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
    pub fn BindAnalyticsModel(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "BindAnalyticsModel",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BindAnalyticsModel",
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
    pub fn BindBeatmapDataAssetFileModel(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "BindBeatmapDataAssetFileModel",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BindBeatmapDataAssetFileModel",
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
    pub fn BindMockPlatformAdditionalContentModel(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(
                            "BindMockPlatformAdditionalContentModel",
                        )
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "BindMockPlatformAdditionalContentModel",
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
    pub fn InstallBindings(
        &mut self,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let __cordl_declaring_class = <Self as quest_hook::libil2cpp::Type>::class();
        let __cordl_self_class = quest_hook::libil2cpp::RefType::as_object(self).class();
        let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = __cordl_self_class
            .find_method_by_vtable(__cordl_declaring_class, 7u16)
            .unwrap_or_else(|| {
                panic!(
                    "no vtable method found for slot {} of {}",
                    7u16, "InstallBindings"
                )
            });
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = __cordl_base_method;
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        arguments: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor =
            {
                static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                    std::sync::OnceLock::new();
                *METHOD.get_or_init(|| {
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::PlatformInstaller_Arguments,
                        >), (), (), 1usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching constructor found for {}(...) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class()
                            )
                        })
                })
            };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, (arguments))? };
        Ok(__cordl_object.into())
    }
    pub fn _InstallBindings_b__3_0(
        &mut self,
        featureFlagService: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::FeatureFlags::IFeatureFlagService,
        >,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher>,
    > {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::BeatSaber::FeatureFlags::IFeatureFlagService,
                        >), (), quest_hook::libil2cpp::Gc<
                            crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher,
                        >, 1usize>("<InstallBindings>b__3_0")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "<InstallBindings>b__3_0",
                                1usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::Analytics::Gameplay::GameplayEventsDispatcher,
        > = unsafe { cordl_method_info.invoke_unchecked(self, (featureFlagService))? };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        arguments: quest_hook::libil2cpp::Gc<crate::GlobalNamespace::PlatformInstaller_Arguments>,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::PlatformInstaller_Arguments,
                        >), (), quest_hook::libil2cpp::Void, 1usize>(".ctor")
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
            unsafe { cordl_method_info.invoke_unchecked(self, (arguments))? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_PlatformInstaller")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::PlatformInstaller {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_PlatformInstaller")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::PlatformInstaller {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_PlatformInstaller+Arguments")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct PlatformInstaller_Arguments {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub useMock: bool,
    pub analyticsManager: quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
    pub platform: quest_hook::libil2cpp::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
    pub isPlatformPersisted: bool,
    pub mockPlatformAdditionalContentModelInitialData: quest_hook::libil2cpp::Gc<
        crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO,
    >,
    pub graphAppId: u64,
    pub graphQLClientProviderInstaller:
        quest_hook::libil2cpp::Gc<crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO>,
}
#[cfg(feature = "cordl_class_PlatformInstaller+Arguments")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::PlatformInstaller_Arguments {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "PlatformInstaller/Arguments";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "PlatformInstaller/Arguments")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "PlatformInstaller/Arguments")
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
#[cfg(feature = "PlatformInstaller+Arguments")]
impl std::ops::Deref for crate::GlobalNamespace::PlatformInstaller_Arguments {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "PlatformInstaller+Arguments")]
impl std::ops::DerefMut for crate::GlobalNamespace::PlatformInstaller_Arguments {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "PlatformInstaller+Arguments")]
impl crate::GlobalNamespace::PlatformInstaller_Arguments {
    pub fn New(
        useMock: bool,
        analyticsManager: quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        platform: quest_hook::libil2cpp::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
        isPlatformPersisted: bool,
        mockPlatformAdditionalContentModelInitialData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO,
        >,
        graphAppId: u64,
        graphQLClientProviderInstaller: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO,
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
                        quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
                        quest_hook::libil2cpp::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
                        bool,
                        quest_hook::libil2cpp::Gc<
                            crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO,
                        >,
                        u64,
                        quest_hook::libil2cpp::Gc<
                            crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO,
                        >,
                    ), (), (), 7usize>(".ctor")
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
                    useMock,
                    analyticsManager,
                    platform,
                    isPlatformPersisted,
                    mockPlatformAdditionalContentModelInitialData,
                    graphAppId,
                    graphQLClientProviderInstaller,
                ),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(
        &mut self,
        useMock: bool,
        analyticsManager: quest_hook::libil2cpp::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        platform: quest_hook::libil2cpp::Gc<crate::OculusStudios::Platform::Core::IPlatform>,
        isPlatformPersisted: bool,
        mockPlatformAdditionalContentModelInitialData: quest_hook::libil2cpp::Gc<
            crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO,
        >,
        graphAppId: u64,
        graphQLClientProviderInstaller: quest_hook::libil2cpp::Gc<
            crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<
                            (
                                bool,
                                quest_hook::libil2cpp::Gc<
                                    crate::OSCE::Analytics::AnalyticsManager,
                                >,
                                quest_hook::libil2cpp::Gc<
                                    crate::OculusStudios::Platform::Core::IPlatform,
                                >,
                                bool,
                                quest_hook::libil2cpp::Gc<
                                    crate::GlobalNamespace::MockPlatformAdditionalContentModelInitialDataSO,
                                >,
                                u64,
                                quest_hook::libil2cpp::Gc<
                                    crate::BeatSaber::GraphQL::GraphQLClientProviderInstallerSO,
                                >,
                            ),
                            (),
                            quest_hook::libil2cpp::Void,
                            7usize,
                        >(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(), ".ctor",
                                7usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (
                    useMock,
                    analyticsManager,
                    platform,
                    isPlatformPersisted,
                    mockPlatformAdditionalContentModelInitialData,
                    graphAppId,
                    graphQLClientProviderInstaller,
                ),
            )?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_PlatformInstaller+Arguments")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::PlatformInstaller_Arguments
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_PlatformInstaller+Arguments")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::GlobalNamespace::PlatformInstaller_Arguments
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
