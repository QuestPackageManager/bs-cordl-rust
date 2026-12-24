use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncSceneContextLoadersQueue")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncSceneContextLoadersQueue", feature = "BGLib+AppFlow+Initialization+AsyncSceneContextLoadersQueue")]
    class AsyncSceneContextLoadersQueue: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _loadersQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::AppFlow::Initialization::ConcurrentAsyncLoaders>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_loadersQueue() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BGLib::AppFlow::Initialization::ConcurrentAsyncLoaders>>>;
        }
    }
}
