use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+Disposables+CompositeDisposable")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension.Disposables", "CompositeDisposable", feature = "BGLib+DotnetExtension+Disposables+CompositeDisposable")]
    class CompositeDisposable: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _disposables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::IDisposable>>>,
        }
        methods {
            inst fn Add_IDisposable0(item: __il::Gc<crate::System::IDisposable>) = "Add";
            inst fn Add_Il2CppArray1(disposables: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::IDisposable>>>) = "Add";
            inst fn Dispose();
            ctor fn New_Il2CppArray1(disposables: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::IDisposable>>>);
            ctor fn New_i32_0(capacity: i32);
            inst fn _ctor_Il2CppArray1(disposables: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::IDisposable>>>) = ".ctor";
            inst fn _ctor_i32_0(capacity: i32) = ".ctor";
        }
    }
}
