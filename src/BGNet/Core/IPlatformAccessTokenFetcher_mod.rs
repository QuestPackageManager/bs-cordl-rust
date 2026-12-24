use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGNet+Core+IPlatformAccessTokenFetcher")]
cordl_type! {
    #[il2cpp("BGNet.Core", "IPlatformAccessTokenFetcher", feature = "BGNet+Core+IPlatformAccessTokenFetcher")]
    interface IPlatformAccessTokenFetcher, contract = IPlatformAccessTokenFetcher_Methods {
        methods {
            virtual(0) fn GetXPlatformAccessToken(cancellationToken: crate::System::Threading::CancellationToken, skipCache: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::GlobalNamespace::XPlatformAccessTokenData>>;
        }
    }
}
