use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+SingletonMarkRegistry")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "SingletonMarkRegistry", feature = "Zenject+Internal+SingletonMarkRegistry")]
    class SingletonMarkRegistry: __il::Il2CppObject {
        fields {
            pub _boundSingletons: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>,
            pub _boundNonSingletons: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>,
        }
        methods {
            inst fn MarkNonSingleton(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn MarkSingleton(_cordl_type: __il::Gc<crate::System::Type>);
            ctor fn New();
            inst fn Unmark(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor() = ".ctor";
        }
    }
}
