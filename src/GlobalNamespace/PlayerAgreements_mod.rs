use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerAgreements")]
cordl_type! {
    #[il2cpp("", "PlayerAgreements", feature = "PlayerAgreements")]
    class PlayerAgreements: __il::Il2CppObject {
        fields {
            pub agreedToEulaEvent: __il::Gc<crate::System::Action>,
            pub eulaVersion: i32,
            pub privacyPolicyVersion: i32,
            pub privacyPolicyNoticeVersion: i32,
            pub healthAndSafetyVersion: i32,
            pub playerSensitivityFlagVersion: i32,
            pub endOfLifeNoticeVersion: i32,
        }
        consts {
            kCurrentEndOfLifeNoticeVersion: i32 = 1i32;
            kCurrentEulaVersion: i32 = 5i32;
            kCurrentHealthAndSafetyVersion: i32 = 1i32;
            kCurrentPlayerSensitivityFlagVersion: i32 = 3i32;
            kCurrentPrivacyPolicyNoticeVersion: i32 = 1i32;
            kCurrentPrivacyPolicyVersion: i32 = 5i32;
            kFirstEulaVersion: i32 = 1i32;
            kFirstPrivacyPolicyVersion: i32 = 1i32;
        }
        methods {
            inst fn AgreeToEndOfLifeNotice();
            inst fn AgreeToEula();
            inst fn AgreeToHealthAndSafety();
            inst fn AgreeToPlayerSensitivityFlag();
            inst fn AgreeToPrivacyPolicy();
            inst fn AgreeToPrivacyPolicyNotice();
            inst fn AgreedToAnyPreviousEula() -> bool;
            inst fn AgreedToAnyPreviousHealthAndSafety() -> bool;
            inst fn AgreedToAnyPreviousPlayerSensitivityFlag() -> bool;
            inst fn AgreedToAnyPreviousPrivacyPolicy() -> bool;
            inst fn AgreedToEndOfLifeNotice() -> bool;
            inst fn AgreedToEula() -> bool;
            inst fn AgreedToHealthAndSafety() -> bool;
            inst fn AgreedToPlayerSenstivityFlag() -> bool;
            inst fn AgreedToPreviousPrivacyPolicy() -> bool;
            inst fn AgreedToPrivacyPolicy() -> bool;
            inst fn AgreedToPrivacyPolicyNotice() -> bool;
            ctor fn New_0();
            ctor fn New_i32_i32_i32_i32_i32_i32_1(eulaVersion: i32, privacyPolicyVersion: i32, privacyPolicyNoticeVersion: i32, healthAndSafetyVersion: i32, playerSensitivityFlagVersion: i32, endOfLifeNoticeVersion: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_i32_1(eulaVersion: i32, privacyPolicyVersion: i32, privacyPolicyNoticeVersion: i32, healthAndSafetyVersion: i32, playerSensitivityFlagVersion: i32, endOfLifeNoticeVersion: i32) = ".ctor";
            inst fn add_agreedToEulaEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_agreedToEulaEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
