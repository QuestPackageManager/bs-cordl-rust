use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNatPunchListener")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNatPunchListener", feature = "LiteNetLib+EventBasedNatPunchListener")]
    class EventBasedNatPunchListener: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::INatPunchListener,
        }
        fields {
            pub NatIntroductionRequest: __il::Gc<crate::LiteNetLib::EventBasedNatPunchListener_OnNatIntroductionRequest>,
            pub NatIntroductionSuccess: __il::Gc<crate::LiteNetLib::EventBasedNatPunchListener_OnNatIntroductionSuccess>,
        }
        types {
            #[cfg(feature = "LiteNetLib+EventBasedNatPunchListener+OnNatIntroductionRequest")]
            pub OnNatIntroductionRequest = crate::LiteNetLib::EventBasedNatPunchListener_OnNatIntroductionRequest;
            #[cfg(feature = "LiteNetLib+EventBasedNatPunchListener+OnNatIntroductionSuccess")]
            pub OnNatIntroductionSuccess = crate::LiteNetLib::EventBasedNatPunchListener_OnNatIntroductionSuccess;
        }
        methods {
            inst fn LiteNetLib_INatPunchListener_OnNatIntroductionRequest(localEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, token: __il::Gc<__il::Il2CppString>) = "LiteNetLib.INatPunchListener.OnNatIntroductionRequest";
            inst fn LiteNetLib_INatPunchListener_OnNatIntroductionSuccess(targetEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, _cordl_type: crate::LiteNetLib::NatAddressType, token: __il::Gc<__il::Il2CppString>) = "LiteNetLib.INatPunchListener.OnNatIntroductionSuccess";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_NatIntroductionRequest(value: __il::Gc<crate::LiteNetLib::EventBasedNatPunchListener_OnNatIntroductionRequest>);
            inst fn add_NatIntroductionSuccess(value: __il::Gc<crate::LiteNetLib::EventBasedNatPunchListener_OnNatIntroductionSuccess>);
            inst fn remove_NatIntroductionRequest(value: __il::Gc<crate::LiteNetLib::EventBasedNatPunchListener_OnNatIntroductionRequest>);
            inst fn remove_NatIntroductionSuccess(value: __il::Gc<crate::LiteNetLib::EventBasedNatPunchListener_OnNatIntroductionSuccess>);
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNatPunchListener+OnNatIntroductionRequest")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNatPunchListener/OnNatIntroductionRequest", feature = "LiteNetLib+EventBasedNatPunchListener+OnNatIntroductionRequest")]
    class EventBasedNatPunchListener_OnNatIntroductionRequest: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(localEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, token: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(localEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, remoteEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, token: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LiteNetLib+EventBasedNatPunchListener+OnNatIntroductionSuccess")]
cordl_type! {
    #[il2cpp("LiteNetLib", "EventBasedNatPunchListener/OnNatIntroductionSuccess", feature = "LiteNetLib+EventBasedNatPunchListener+OnNatIntroductionSuccess")]
    class EventBasedNatPunchListener_OnNatIntroductionSuccess: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(targetEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, _cordl_type: crate::LiteNetLib::NatAddressType, token: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(targetEndPoint: __il::Gc<crate::System::Net::IPEndPoint>, _cordl_type: crate::LiteNetLib::NatAddressType, token: __il::Gc<__il::Il2CppString>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
