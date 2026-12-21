use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InternetConnectionChecker")]
cordl_type! {
    #[il2cpp("", "InternetConnectionChecker", feature = "InternetConnectionChecker")]
    class InternetConnectionChecker: __il::Il2CppObject {
        methods {
            static fn IsConnectedToInternetAsync(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
