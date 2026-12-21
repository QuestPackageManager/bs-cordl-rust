use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+ConcurrentAsyncLoaders")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "ConcurrentAsyncLoaders", feature = "BGLib+AppFlow+Initialization+ConcurrentAsyncLoaders")]
    class ConcurrentAsyncLoaders: __il::Il2CppObject {
        fields {
            pub _asyncLoaders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::AppFlow::Initialization::AsyncLoader>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_asyncLoaders() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BGLib::AppFlow::Initialization::AsyncLoader>>>;
        }
    }
}
