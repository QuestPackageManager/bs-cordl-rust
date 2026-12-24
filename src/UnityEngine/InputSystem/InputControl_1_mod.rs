use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControl_1")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControl`1", feature = "UnityEngine+InputSystem+InputControl_1")]
    class InputControl_1<TValue>: crate::UnityEngine::InputSystem::InputControl, contract = InputControl_1_Methods {
        fields {
            pub m_ProcessorStack: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputProcessor_1<TValue>>>,
            pub m_CachedValue: TValue,
            pub m_UnprocessedCachedValue: TValue,
            pub evaluateProcessorsEveryRead: bool,
        }
        methods {
            virtual(16) fn AddProcessor(processor: __il::Gc<__il::Il2CppObject>);
            static fn CompareValue_ByRefMut_ByRefMut0(firstValue: __il::ByRefMut<TValue>, secondValue: __il::ByRefMut<TValue>) -> bool = "CompareValue";
            virtual(12) fn CompareValue_Il2CppObject_Il2CppObject1(firstStatePtr: __il::Gc<__il::Il2CppObject>, secondStatePtr: __il::Gc<__il::Il2CppObject>) -> bool = "CompareValue";
            virtual(13) fn FinishSetup();
            ctor fn New();
            inst fn ProcessValue_ByRefMut1(value: __il::ByRefMut<TValue>) = "ProcessValue";
            inst fn ProcessValue_TValue0(value: TValue) -> TValue = "ProcessValue";
            inst fn ReadDefaultValue() -> TValue;
            inst fn ReadUnprocessedValue() -> TValue;
            abstract(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> TValue;
            inst fn ReadUnprocessedValueFromStateWithCaching(statePtr: __il::Gc<__il::Il2CppObject>) -> TValue;
            inst fn ReadValue() -> TValue;
            virtual(7) fn ReadValueFromBufferAsObject(buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadValueFromPreviousFrame() -> TValue;
            inst fn ReadValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> TValue;
            virtual(8) fn ReadValueFromStateAsObject(statePtr: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(9) fn ReadValueFromStateIntoBuffer(statePtr: __il::Gc<__il::Il2CppObject>, bufferPtr: __il::Gc<__il::Il2CppObject>, bufferSize: i32);
            inst fn ReadValueFromStateWithCaching(statePtr: __il::Gc<__il::Il2CppObject>) -> TValue;
            inst fn TryGetProcessor<TProcessor>() -> TProcessor;
            virtual(10) fn WriteValueFromBufferIntoState(bufferPtr: __il::Gc<__il::Il2CppObject>, bufferSize: i32, statePtr: __il::Gc<__il::Il2CppObject>);
            virtual(11) fn WriteValueFromObjectIntoState(value: __il::Gc<__il::Il2CppObject>, statePtr: __il::Gc<__il::Il2CppObject>);
            virtual(18) fn WriteValueIntoState(value: TValue, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_processors() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputProcessor_1<TValue>>>>;
            inst fn get_unprocessedValue() -> TValue as __il::ByRefMut<TValue>;
            inst fn get_value() -> TValue as __il::ByRefMut<TValue>;
            virtual(5) fn get_valueSizeInBytes() -> i32;
            virtual(4) fn get_valueType() -> __il::Gc<crate::System::Type>;
        }
    }
}
