use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+IRemotingTypeInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "IRemotingTypeInfo", feature = "System+Runtime+Remoting+IRemotingTypeInfo")]
    interface IRemotingTypeInfo, contract = IRemotingTypeInfo_Methods {
        methods {
            virtual(1) fn CanCastTo(fromType: __il::Gc<crate::System::Type>, o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(0) fn get_TypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
