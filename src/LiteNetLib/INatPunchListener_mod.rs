use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+INatPunchListener")]
cordl_type! {
    #[il2cpp("LiteNetLib", "INatPunchListener", feature = "LiteNetLib+INatPunchListener")]
    interface INatPunchListener, contract = INatPunchListener_Methods {
        methods {
            virtual(0) fn OnNatIntroductionRequest(localEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, token: __il::Gc<__il::Il2CppString>);
            virtual(1) fn OnNatIntroductionSuccess(targetEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, _cordl_type: crate::LiteNetLib::NatAddressType, token: __il::Gc<__il::Il2CppString>);
        }
    }
}
