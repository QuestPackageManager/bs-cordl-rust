use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+GameLift+IGameLiftPlayerSessionProvider")]
cordl_type! {
    #[il2cpp("BGNet.Core.GameLift", "IGameLiftPlayerSessionProvider", feature = "BGNet+Core+GameLift+IGameLiftPlayerSessionProvider")]
    interface IGameLiftPlayerSessionProvider, contract = IGameLiftPlayerSessionProvider_Methods {
        implements {
            crate::GlobalNamespace::IPollable,
        }
        methods {
            virtual(0) fn GetGameLiftPlayerSessionInfo(authenticationTokenProvider: __il::Gc<crate::GlobalNamespace::IAuthenticationTokenProvider>, userId: __il::Gc<__il::Il2CppString>, beatmapLevelSelectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, gameplayServerConfiguration: crate::GlobalNamespace::GameplayServerConfiguration, secret: __il::Gc<__il::Il2CppString>, code: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BGNet::Core::GameLift::PlayerSessionInfo>>>;
        }
    }
}
