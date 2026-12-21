use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+SpanAction_2")]
cordl_type! {
    #[il2cpp("System.Buffers", "SpanAction`2", feature = "System+Buffers+SpanAction_2")]
    class SpanAction_2<T, TArg>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(span: crate::System::Span_1<T>, arg: TArg);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
