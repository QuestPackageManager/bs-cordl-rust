use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+ChallengeOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "ChallengeOptions", feature = "Oculus+Platform+ChallengeOptions")]
    class ChallengeOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetDescription(value: __il::Gc<__il::Il2CppString>);
            inst fn SetEndDate(value: crate::System::DateTime);
            inst fn SetIncludeActiveChallenges(value: bool);
            inst fn SetIncludeFutureChallenges(value: bool);
            inst fn SetIncludePastChallenges(value: bool);
            inst fn SetLeaderboardName(value: __il::Gc<__il::Il2CppString>);
            inst fn SetStartDate(value: crate::System::DateTime);
            inst fn SetTitle(value: __il::Gc<__il::Il2CppString>);
            inst fn SetViewerFilter(value: crate::Oculus::Platform::ChallengeViewerFilter);
            inst fn SetVisibility(value: crate::Oculus::Platform::ChallengeVisibility);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::ChallengeOptions>) -> crate::System::IntPtr;
        }
    }
}
