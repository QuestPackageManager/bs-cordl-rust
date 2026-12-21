use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+FtpWebRequestCreator")]
cordl_type! {
    #[il2cpp("System.Net", "FtpWebRequestCreator", feature = "System+Net+FtpWebRequestCreator")]
    class FtpWebRequestCreator: __il::Il2CppObject {
        implements {
            crate::System::Net::IWebRequestCreate,
        }
        methods {
            inst fn Create(uri: __il::Gc<crate::System::Uri>) -> __il::Gc<crate::System::Net::WebRequest>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
