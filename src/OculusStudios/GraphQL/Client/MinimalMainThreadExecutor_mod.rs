use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+MinimalMainThreadExecutor")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "MinimalMainThreadExecutor", feature = "OculusStudios+GraphQL+Client+MinimalMainThreadExecutor")]
    class MinimalMainThreadExecutor: __il::Il2CppObject {
        fields {
            pub actions_: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Action>>>,
            pub toRun_: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Action>>>,
        }
        methods {
            ctor fn New();
            inst fn RunOnMainThread(runnable: __il::Gc<crate::System::Action>);
            inst fn RunPendingActions();
            inst fn StartOnMainThread(func: __il::Gc<crate::System::Collections::IEnumerator>, enableStop: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
