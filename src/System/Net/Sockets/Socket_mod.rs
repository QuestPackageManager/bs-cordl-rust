use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Sockets+Socket")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "Socket", feature = "System+Net+Sockets+Socket")]
    class Socket: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _cachedTaskEventArgs: __il::Gc<crate::System::Net::Sockets::Socket_CachedEventArgs>,
            pub is_closed: bool,
            pub is_listening: bool,
            pub useOverlappedIO: bool,
            pub linger_timeout: i32,
            pub addressFamily: crate::System::Net::Sockets::AddressFamily,
            pub socketType: crate::System::Net::Sockets::SocketType,
            pub protocolType: crate::System::Net::Sockets::ProtocolType,
            pub m_Handle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>,
            pub seed_endpoint: __il::Gc<crate::System::Net::EndPoint>,
            pub ReadSem: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub WriteSem: __il::Gc<crate::System::Threading::SemaphoreSlim>,
            pub is_blocking: bool,
            pub is_bound: bool,
            pub is_connected: bool,
            pub m_IntCleanedUp: i32,
            pub connect_in_progress: bool,
            pub _cordl_ID: i32,
        }
        consts {
            DefaultCloseTimeout: i32 = -1i32;
            SOCKET_CLOSED_CODE: i32 = 10004i32;
            TIMEOUT_EXCEPTION_MSG: &'static str = "A connection attempt failed because the connected party did not properly respondafter a period of time, or established connection failed because connected host has failed to respond";
        }
        types {
            #[cfg(feature = "System+Net+Sockets+Socket+AwaitableSocketAsyncEventArgs")]
            pub AwaitableSocketAsyncEventArgs = crate::System::Net::Sockets::Socket_AwaitableSocketAsyncEventArgs;
            #[cfg(feature = "System+Net+Sockets+Socket+CachedEventArgs")]
            pub CachedEventArgs = crate::System::Net::Sockets::Socket_CachedEventArgs;
            #[cfg(feature = "System+Net+Sockets+Socket+Int32TaskSocketAsyncEventArgs")]
            pub Int32TaskSocketAsyncEventArgs = crate::System::Net::Sockets::Socket_Int32TaskSocketAsyncEventArgs;
            #[cfg(feature = "System+Net+Sockets+Socket+TaskSocketAsyncEventArgs_1")]
            pub TaskSocketAsyncEventArgs_1<TResult> = crate::System::Net::Sockets::Socket_TaskSocketAsyncEventArgs_1<TResult>;
            #[cfg(feature = "System+Net+Sockets+Socket+WSABUF")]
            pub WSABUF = crate::System::Net::Sockets::Socket_WSABUF;
        }
        methods {
            inst fn AcceptAsync(e: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>) -> bool;
            inst fn Accept_0() -> __il::Gc<crate::System::Net::Sockets::Socket> = "Accept";
            inst fn Accept_Socket1(acceptSocket: __il::Gc<crate::System::Net::Sockets::Socket>) = "Accept";
            static fn Accept_icall(sock: crate::System::IntPtr, error: __il::ByRefMut<i32>, blocking: bool) -> crate::System::IntPtr;
            static fn Accept_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, error: __il::ByRefMut<i32>, blocking: bool) -> __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>;
            static fn Available_icall(socket: crate::System::IntPtr, error: __il::ByRefMut<i32>) -> i32;
            static fn Available_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, error: __il::ByRefMut<i32>) -> i32;
            inst fn BeginAccept(callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn BeginConnect_EndPoint_AsyncCallback_Il2CppObject2(remoteEP: __il::Gc<crate::System::Net::EndPoint>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult> = "BeginConnect";
            inst fn BeginConnect_IPAddress_i32_AsyncCallback_Il2CppObject0(address: __il::Gc<crate::System::Net::IPAddress>, port: i32, requestCallback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult> = "BeginConnect";
            inst fn BeginConnect_Il2CppString_i32_AsyncCallback_Il2CppObject1(host: __il::Gc<__il::Il2CppString>, port: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult> = "BeginConnect";
            static fn BeginMConnect(sockares: __il::Gc<crate::System::Net::Sockets::SocketAsyncResult>) -> bool;
            inst fn BeginReceiveFrom(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, remoteEP: __il::ByRefMut<__il::Gc<crate::System::Net::EndPoint>>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn BeginReceive_AsyncCallback_Il2CppObject0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult> = "BeginReceive";
            inst fn BeginReceive_ByRefMut_AsyncCallback_Il2CppObject1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult> = "BeginReceive";
            static fn BeginSConnect(sockares: __il::Gc<crate::System::Net::Sockets::SocketAsyncResult>) -> bool;
            static fn BeginSendCallback(sockares: __il::Gc<crate::System::Net::Sockets::SocketAsyncResult>, sent_so_far: i32);
            inst fn BeginSendTo(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, remoteEP: __il::Gc<crate::System::Net::EndPoint>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            static fn BeginSendToCallback(sockares: __il::Gc<crate::System::Net::Sockets::SocketAsyncResult>, sent_so_far: i32);
            inst fn BeginSend_AsyncCallback_Il2CppObject0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult> = "BeginSend";
            inst fn BeginSend_ByRefMut_AsyncCallback_Il2CppObject1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult> = "BeginSend";
            inst fn Bind(localEP: __il::Gc<crate::System::Net::EndPoint>);
            static fn Bind_icall(sock: crate::System::IntPtr, sa: __il::Gc<crate::System::Net::SocketAddress>, error: __il::ByRefMut<i32>);
            static fn Bind_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, sa: __il::Gc<crate::System::Net::SocketAddress>, error: __il::ByRefMut<i32>);
            static fn Blocking_icall(socket: crate::System::IntPtr, block: bool, error: __il::ByRefMut<i32>);
            static fn Blocking_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, block: bool, error: __il::ByRefMut<i32>);
            inst fn CanTryAddressFamily(family: crate::System::Net::Sockets::AddressFamily) -> bool;
            inst fn Close_0() = "Close";
            inst fn Close_i32_1(timeout: i32) = "Close";
            static fn Close_icall(socket: crate::System::IntPtr, error: __il::ByRefMut<i32>);
            static fn CompleteAccept(s: __il::Gc<crate::System::Net::Sockets::Socket>, saea: __il::Gc<crate::System::Net::Sockets::Socket_TaskSocketAsyncEventArgs_1<__il::Gc<crate::System::Net::Sockets::Socket>>>);
            static fn CompleteSendReceive(s: __il::Gc<crate::System::Net::Sockets::Socket>, saea: __il::Gc<crate::System::Net::Sockets::Socket_Int32TaskSocketAsyncEventArgs>, isReceive: bool);
            inst fn Connect_EndPoint1(remoteEP: __il::Gc<crate::System::Net::EndPoint>) = "Connect";
            inst fn Connect_IPAddress_i32_0(address: __il::Gc<crate::System::Net::IPAddress>, port: i32) = "Connect";
            static fn Connect_icall(sock: crate::System::IntPtr, sa: __il::Gc<crate::System::Net::SocketAddress>, error: __il::ByRefMut<i32>, blocking: bool);
            static fn Connect_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, sa: __il::Gc<crate::System::Net::SocketAddress>, error: __il::ByRefMut<i32>, blocking: bool);
            inst fn Disconnect(reuseSocket: bool);
            static fn Disconnect_icall(sock: crate::System::IntPtr, reuse: bool, error: __il::ByRefMut<i32>);
            static fn Disconnect_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, reuse: bool, error: __il::ByRefMut<i32>);
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EndAccept_ByRefMut_ByRefMut_IAsyncResult1(buffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, bytesTransferred: __il::ByRefMut<i32>, asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Net::Sockets::Socket> = "EndAccept";
            inst fn EndAccept_IAsyncResult0(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Net::Sockets::Socket> = "EndAccept";
            inst fn EndConnect(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn EndDisconnect(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn EndReceiveFrom(asyncResult: __il::Gc<crate::System::IAsyncResult>, endPoint: __il::ByRefMut<__il::Gc<crate::System::Net::EndPoint>>) -> i32;
            inst fn EndReceiveFrom_internal(sockares: __il::Gc<crate::System::Net::Sockets::SocketAsyncResult>, ares: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>) -> i32;
            inst fn EndReceive_ByRefMut1(asyncResult: __il::Gc<crate::System::IAsyncResult>, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "EndReceive";
            inst fn EndReceive_IAsyncResult0(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32 = "EndReceive";
            inst fn EndSendTo(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            inst fn EndSend_ByRefMut1(asyncResult: __il::Gc<crate::System::IAsyncResult>, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "EndSend";
            inst fn EndSend_IAsyncResult0(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32 = "EndSend";
            virtual(1) fn Finalize();
            static fn GetException(error: crate::System::Net::Sockets::SocketError, wrapExceptionsInIOExceptions: bool) -> __il::Gc<crate::System::Exception>;
            inst fn GetSocketOption(optionLevel: crate::System::Net::Sockets::SocketOptionLevel, optionName: crate::System::Net::Sockets::SocketOptionName) -> __il::Gc<__il::Il2CppObject>;
            static fn GetSocketOption_obj_icall(socket: crate::System::IntPtr, level: crate::System::Net::Sockets::SocketOptionLevel, name: crate::System::Net::Sockets::SocketOptionName, obj_val: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, error: __il::ByRefMut<i32>);
            static fn GetSocketOption_obj_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, level: crate::System::Net::Sockets::SocketOptionLevel, name: crate::System::Net::Sockets::SocketOptionName, obj_val: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, error: __il::ByRefMut<i32>);
            inst fn IOControl_IOControlCode0(ioControlCode: crate::System::Net::Sockets::IOControlCode, optionInValue: __il::Gc<__il::Il2CppArray<u8>>, optionOutValue: __il::Gc<__il::Il2CppArray<u8>>) -> i32 = "IOControl";
            inst fn IOControl_i32_1(ioControlCode: i32, optionInValue: __il::Gc<__il::Il2CppArray<u8>>, optionOutValue: __il::Gc<__il::Il2CppArray<u8>>) -> i32 = "IOControl";
            static fn IOControl_icall(sock: crate::System::IntPtr, ioctl_code: i32, input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>, error: __il::ByRefMut<i32>) -> i32;
            static fn IOControl_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, ioctl_code: i32, input: __il::Gc<__il::Il2CppArray<u8>>, output: __il::Gc<__il::Il2CppArray<u8>>, error: __il::ByRefMut<i32>) -> i32;
            inst fn InitSocketAsyncEventArgs(e: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>, operation: crate::System::Net::Sockets::SocketOperation);
            static fn InitializeSockets();
            inst fn InternalShutdown(how: crate::System::Net::Sockets::SocketShutdown);
            static fn IsProtocolSupported(networkInterface: crate::System::Net::NetworkInformation::NetworkInterfaceComponent) -> bool;
            static fn IsProtocolSupported_internal(networkInterface: crate::System::Net::NetworkInformation::NetworkInterfaceComponent) -> bool;
            inst fn Linger(handle: crate::System::IntPtr);
            inst fn Listen(backlog: i32);
            static fn Listen_icall(sock: crate::System::IntPtr, backlog: i32, error: __il::ByRefMut<i32>);
            static fn Listen_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, backlog: i32, error: __il::ByRefMut<i32>);
            static fn LocalEndPoint_icall(socket: crate::System::IntPtr, family: i32, error: __il::ByRefMut<i32>) -> __il::Gc<crate::System::Net::SocketAddress>;
            static fn LocalEndPoint_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, family: i32, error: __il::ByRefMut<i32>) -> __il::Gc<crate::System::Net::SocketAddress>;
            ctor fn New_AddressFamily_SocketType_ProtocolType0(addressFamily: crate::System::Net::Sockets::AddressFamily, socketType: crate::System::Net::Sockets::SocketType, protocolType: crate::System::Net::Sockets::ProtocolType);
            ctor fn New_SafeSocketHandle1(family: crate::System::Net::Sockets::AddressFamily, _cordl_type: crate::System::Net::Sockets::SocketType, proto: crate::System::Net::Sockets::ProtocolType, safe_handle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>);
            inst fn Poll(microSeconds: i32, mode: crate::System::Net::Sockets::SelectMode) -> bool;
            static fn Poll_icall(socket: crate::System::IntPtr, mode: crate::System::Net::Sockets::SelectMode, timeout: i32, error: __il::ByRefMut<i32>) -> bool;
            static fn Poll_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, mode: crate::System::Net::Sockets::SelectMode, timeout: i32, error: __il::ByRefMut<i32>) -> bool;
            inst fn QueueIOSelectorJob(sem: __il::Gc<crate::System::Threading::SemaphoreSlim>, handle: crate::System::IntPtr, job: __il::Gc<crate::System::IOSelectorJob>);
            inst fn ReceiveAsyncApm(buffer: crate::System::Memory_1<u8>, socketFlags: crate::System::Net::Sockets::SocketFlags) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn ReceiveAsync_Memory_1_SocketFlags__cordl_bool_CancellationToken0(buffer: crate::System::Memory_1<u8>, socketFlags: crate::System::Net::Sockets::SocketFlags, fromNetworkStream: bool, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32> = "ReceiveAsync";
            inst fn ReceiveAsync_SocketAsyncEventArgs1(e: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>) -> bool = "ReceiveAsync";
            inst fn ReceiveFrom_Il2CppArray0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, remoteEP: __il::ByRefMut<__il::Gc<crate::System::Net::EndPoint>>) -> i32 = "ReceiveFrom";
            inst fn ReceiveFrom_Il2CppArray_ByRefMut1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, remoteEP: __il::ByRefMut<__il::Gc<crate::System::Net::EndPoint>>, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "ReceiveFrom";
            inst fn ReceiveFrom_Memory_1_ByRefMut2(buffer: crate::System::Memory_1<u8>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, remoteEP: __il::ByRefMut<__il::Gc<crate::System::Net::EndPoint>>, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "ReceiveFrom";
            static fn ReceiveFrom_icall(sock: crate::System::IntPtr, buffer: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, sockaddr: __il::ByRefMut<__il::Gc<crate::System::Net::SocketAddress>>, error: __il::ByRefMut<i32>, blocking: bool) -> i32;
            static fn ReceiveFrom_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, buffer: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, sockaddr: __il::ByRefMut<__il::Gc<crate::System::Net::SocketAddress>>, error: __il::ByRefMut<i32>, blocking: bool) -> i32;
            inst fn Receive_IList_1_SocketFlags1(buffers: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::ArraySegment_1<u8>>>, socketFlags: crate::System::Net::Sockets::SocketFlags) -> i32 = "Receive";
            inst fn Receive_IList_1_SocketFlags_ByRefMut4(buffers: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::ArraySegment_1<u8>>>, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "Receive";
            inst fn Receive_Il2CppArray_i32_i32_SocketFlags0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags) -> i32 = "Receive";
            inst fn Receive_Il2CppArray_i32_i32_SocketFlags_ByRefMut2(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "Receive";
            inst fn Receive_Memory_1_i32_i32_SocketFlags_ByRefMut3(buffer: crate::System::Memory_1<u8>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "Receive";
            inst fn Receive_Span_1_SocketFlags_ByRefMut5(buffer: crate::System::Span_1<u8>, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "Receive";
            static fn Receive_array_icall(sock: crate::System::IntPtr, bufarray: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, error: __il::ByRefMut<i32>, blocking: bool) -> i32;
            static fn Receive_icall(sock: crate::System::IntPtr, buffer: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, error: __il::ByRefMut<i32>, blocking: bool) -> i32;
            static fn Receive_internal_SafeSocketHandle_Il2CppObject_i32_SocketFlags_ByRefMut__cordl_bool0(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, bufarray: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, error: __il::ByRefMut<i32>, blocking: bool) -> i32 = "Receive_internal";
            static fn Receive_internal_SafeSocketHandle_Il2CppObject_i32_SocketFlags_ByRefMut__cordl_bool1(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, buffer: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, error: __il::ByRefMut<i32>, blocking: bool) -> i32 = "Receive_internal";
            inst fn RemapIPEndPoint(input: __il::Gc<crate::System::Net::IPEndPoint>) -> __il::Gc<crate::System::Net::IPEndPoint>;
            static fn RemoteEndPoint_icall(socket: crate::System::IntPtr, family: i32, error: __il::ByRefMut<i32>) -> __il::Gc<crate::System::Net::SocketAddress>;
            static fn RemoteEndPoint_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, family: i32, error: __il::ByRefMut<i32>) -> __il::Gc<crate::System::Net::SocketAddress>;
            inst fn ReturnSocketAsyncEventArgs_Socket_Int32TaskSocketAsyncEventArgs__cordl_bool0(saea: __il::Gc<crate::System::Net::Sockets::Socket_Int32TaskSocketAsyncEventArgs>, isReceive: bool) = "ReturnSocketAsyncEventArgs";
            inst fn ReturnSocketAsyncEventArgs_Socket_TaskSocketAsyncEventArgs_1_1(saea: __il::Gc<crate::System::Net::Sockets::Socket_TaskSocketAsyncEventArgs_1<__il::Gc<crate::System::Net::Sockets::Socket>>>) = "ReturnSocketAsyncEventArgs";
            inst fn SendAsync(e: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>) -> bool;
            inst fn SendAsyncApm(buffer: crate::System::ReadOnlyMemory_1<u8>, socketFlags: crate::System::Net::Sockets::SocketFlags) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn SendAsyncForNetworkStream(buffer: crate::System::ReadOnlyMemory_1<u8>, socketFlags: crate::System::Net::Sockets::SocketFlags, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask;
            inst fn SendTo_Il2CppArray0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, remoteEP: __il::Gc<crate::System::Net::EndPoint>) -> i32 = "SendTo";
            inst fn SendTo_Memory_1_1(buffer: crate::System::Memory_1<u8>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, remoteEP: __il::Gc<crate::System::Net::EndPoint>) -> i32 = "SendTo";
            static fn SendTo_icall(sock: crate::System::IntPtr, buffer: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, sa: __il::Gc<crate::System::Net::SocketAddress>, error: __il::ByRefMut<i32>, blocking: bool) -> i32;
            static fn SendTo_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, buffer: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, sa: __il::Gc<crate::System::Net::SocketAddress>, error: __il::ByRefMut<i32>, blocking: bool) -> i32;
            inst fn Send_IList_1_SocketFlags0(buffers: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::ArraySegment_1<u8>>>, socketFlags: crate::System::Net::Sockets::SocketFlags) -> i32 = "Send";
            inst fn Send_IList_1_SocketFlags_ByRefMut4(buffers: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::ArraySegment_1<u8>>>, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "Send";
            inst fn Send_Il2CppArray_i32_i32_SocketFlags1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags) -> i32 = "Send";
            inst fn Send_Il2CppArray_i32_i32_SocketFlags_ByRefMut3(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "Send";
            inst fn Send_ReadOnlySpan_1_SocketFlags_ByRefMut2(buffer: crate::System::ReadOnlySpan_1<u8>, socketFlags: crate::System::Net::Sockets::SocketFlags, errorCode: __il::ByRefMut<crate::System::Net::Sockets::SocketError>) -> i32 = "Send";
            static fn Send_array_icall(sock: crate::System::IntPtr, bufarray: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, error: __il::ByRefMut<i32>, blocking: bool) -> i32;
            static fn Send_icall(sock: crate::System::IntPtr, buffer: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, error: __il::ByRefMut<i32>, blocking: bool) -> i32;
            static fn Send_internal_SafeSocketHandle_Il2CppObject_i32_SocketFlags_ByRefMut__cordl_bool0(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, bufarray: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, error: __il::ByRefMut<i32>, blocking: bool) -> i32 = "Send_internal";
            static fn Send_internal_SafeSocketHandle_Il2CppObject_i32_SocketFlags_ByRefMut__cordl_bool1(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, buffer: __il::Gc<__il::Il2CppObject>, count: i32, flags: crate::System::Net::Sockets::SocketFlags, error: __il::ByRefMut<i32>, blocking: bool) -> i32 = "Send_internal";
            inst fn SetIPProtectionLevel(level: crate::System::Net::Sockets::IPProtectionLevel);
            inst fn SetSocketOption__cordl_bool1(optionLevel: crate::System::Net::Sockets::SocketOptionLevel, optionName: crate::System::Net::Sockets::SocketOptionName, optionValue: bool) = "SetSocketOption";
            inst fn SetSocketOption_i32_2(optionLevel: crate::System::Net::Sockets::SocketOptionLevel, optionName: crate::System::Net::Sockets::SocketOptionName, optionValue: i32) = "SetSocketOption";
            inst fn SetSocketOption_i32__cordl_bool0(optionLevel: crate::System::Net::Sockets::SocketOptionLevel, optionName: crate::System::Net::Sockets::SocketOptionName, optionValue: i32, silent: bool) = "SetSocketOption";
            static fn SetSocketOption_icall(socket: crate::System::IntPtr, level: crate::System::Net::Sockets::SocketOptionLevel, name: crate::System::Net::Sockets::SocketOptionName, obj_val: __il::Gc<__il::Il2CppObject>, byte_val: __il::Gc<__il::Il2CppArray<u8>>, int_val: i32, error: __il::ByRefMut<i32>);
            static fn SetSocketOption_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, level: crate::System::Net::Sockets::SocketOptionLevel, name: crate::System::Net::Sockets::SocketOptionName, obj_val: __il::Gc<__il::Il2CppObject>, byte_val: __il::Gc<__il::Il2CppArray<u8>>, int_val: i32, error: __il::ByRefMut<i32>);
            inst fn Shutdown(how: crate::System::Net::Sockets::SocketShutdown);
            static fn Shutdown_icall(socket: crate::System::IntPtr, how: crate::System::Net::Sockets::SocketShutdown, error: __il::ByRefMut<i32>);
            static fn Shutdown_internal(safeHandle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>, how: crate::System::Net::Sockets::SocketShutdown, error: __il::ByRefMut<i32>);
            inst fn SocketDefaults();
            inst fn SocketOperationToSocketAsyncOperation(op: crate::System::Net::Sockets::SocketOperation) -> crate::System::Net::Sockets::SocketAsyncOperation;
            static fn Socket_icall(family: crate::System::Net::Sockets::AddressFamily, _cordl_type: crate::System::Net::Sockets::SocketType, proto: crate::System::Net::Sockets::ProtocolType, error: __il::ByRefMut<i32>) -> crate::System::IntPtr;
            inst fn ThrowIfBufferNull(buffer: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn ThrowIfBufferOutOfRange(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, _cordl_size: i32);
            inst fn ThrowIfDisposedAndClosed();
            inst fn ThrowIfUdp();
            inst fn ValidateEndIAsyncResult(ares: __il::Gc<crate::System::IAsyncResult>, methodName: __il::Gc<__il::Il2CppString>, argName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::Sockets::SocketAsyncResult>;
            inst fn _ctor_AddressFamily_SocketType_ProtocolType0(addressFamily: crate::System::Net::Sockets::AddressFamily, socketType: crate::System::Net::Sockets::SocketType, protocolType: crate::System::Net::Sockets::ProtocolType) = ".ctor";
            inst fn _ctor_SafeSocketHandle1(family: crate::System::Net::Sockets::AddressFamily, _cordl_type: crate::System::Net::Sockets::SocketType, proto: crate::System::Net::Sockets::ProtocolType, safe_handle: __il::Gc<crate::System::Net::Sockets::SafeSocketHandle>) = ".ctor";
            static fn cancel_blocking_socket_operation(thread: __il::Gc<crate::System::Threading::Thread>);
            inst fn get_AddressFamily() -> crate::System::Net::Sockets::AddressFamily;
            inst fn get_Available() -> i32;
            inst fn get_Blocking() -> bool;
            inst fn get_CleanedUp() -> bool;
            inst fn get_Connected() -> bool;
            inst fn get_DualMode() -> bool;
            static fn get_FamilyHint() -> i32;
            inst fn get_Handle() -> crate::System::IntPtr;
            static fn get_InternalSyncObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsBound() -> bool;
            inst fn get_IsDualMode() -> bool;
            inst fn get_LocalEndPoint() -> __il::Gc<crate::System::Net::EndPoint>;
            static fn get_OSSupportsIPv4() -> bool;
            static fn get_OSSupportsIPv6() -> bool;
            inst fn get_ProtocolType() -> crate::System::Net::Sockets::ProtocolType;
            inst fn get_RemoteEndPoint() -> __il::Gc<crate::System::Net::EndPoint>;
            inst fn get_SocketType() -> crate::System::Net::Sockets::SocketType;
            inst fn get_Ttl() -> i16;
            inst fn set_Blocking(value: bool);
            inst fn set_DontFragment(value: bool);
            inst fn set_DualMode(value: bool);
            inst fn set_EnableBroadcast(value: bool);
            inst fn set_ExclusiveAddressUse(value: bool);
            inst fn set_NoDelay(value: bool);
            inst fn set_ReceiveBufferSize(value: i32);
            inst fn set_ReceiveTimeout(value: i32);
            inst fn set_SendBufferSize(value: i32);
            inst fn set_SendTimeout(value: i32);
            inst fn set_Ttl(value: i16);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Sockets+Socket+AwaitableSocketAsyncEventArgs")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "Socket/AwaitableSocketAsyncEventArgs", feature = "System+Net+Sockets+Socket+AwaitableSocketAsyncEventArgs")]
    class Socket_AwaitableSocketAsyncEventArgs: crate::System::Net::Sockets::SocketAsyncEventArgs {
        implements {
            crate::System::Threading::Tasks::Sources::IValueTaskSource,
            crate::System::Threading::Tasks::Sources::IValueTaskSource_1<i32>,
        }
        fields {
            pub _continuation: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
            pub _executionContext: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub _scheduler: __il::Gc<__il::Il2CppObject>,
            pub _token: i16,
            pub _WrapExceptionsInIOExceptions_k__BackingField: bool,
        }
        methods {
            inst fn CreateException(error: crate::System::Net::Sockets::SocketError) -> __il::Gc<crate::System::Exception>;
            inst fn GetResult(token: i16) -> i32;
            inst fn GetStatus(token: i16) -> crate::System::Threading::Tasks::Sources::ValueTaskSourceStatus;
            inst fn InvokeContinuation(continuation: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, forceAsync: bool);
            ctor fn New();
            inst fn OnCompleted_Action_1_Il2CppObject_i16_ValueTaskSourceOnCompletedFlags1(continuation: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, state: __il::Gc<__il::Il2CppObject>, token: i16, flags: crate::System::Threading::Tasks::Sources::ValueTaskSourceOnCompletedFlags) = "OnCompleted";
            virtual(5) fn OnCompleted_SocketAsyncEventArgs0(_cordl__: __il::Gc<crate::System::Net::Sockets::SocketAsyncEventArgs>) = "OnCompleted";
            inst fn ReceiveAsync(socket: __il::Gc<crate::System::Net::Sockets::Socket>) -> crate::System::Threading::Tasks::ValueTask_1<i32>;
            inst fn Release();
            inst fn Reserve() -> bool;
            inst fn SendAsyncForNetworkStream(socket: __il::Gc<crate::System::Net::Sockets::Socket>) -> crate::System::Threading::Tasks::ValueTask;
            inst fn System_Threading_Tasks_Sources_IValueTaskSource_GetResult(token: i16) = "System.Threading.Tasks.Sources.IValueTaskSource.GetResult";
            inst fn ThrowException(error: crate::System::Net::Sockets::SocketError);
            inst fn ThrowIncorrectTokenException();
            inst fn ThrowMultipleContinuationsException();
            inst fn _ctor() = ".ctor";
            inst fn get_WrapExceptionsInIOExceptions() -> bool;
            inst fn set_WrapExceptionsInIOExceptions(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Sockets+Socket+CachedEventArgs")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "Socket/CachedEventArgs", feature = "System+Net+Sockets+Socket+CachedEventArgs")]
    class Socket_CachedEventArgs: __il::Il2CppObject {
        fields {
            pub TaskAccept: __il::Gc<crate::System::Net::Sockets::Socket_TaskSocketAsyncEventArgs_1<__il::Gc<crate::System::Net::Sockets::Socket>>>,
            pub TaskReceive: __il::Gc<crate::System::Net::Sockets::Socket_Int32TaskSocketAsyncEventArgs>,
            pub TaskSend: __il::Gc<crate::System::Net::Sockets::Socket_Int32TaskSocketAsyncEventArgs>,
            pub ValueTaskReceive: __il::Gc<crate::System::Net::Sockets::Socket_AwaitableSocketAsyncEventArgs>,
            pub ValueTaskSend: __il::Gc<crate::System::Net::Sockets::Socket_AwaitableSocketAsyncEventArgs>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Sockets+Socket+Int32TaskSocketAsyncEventArgs")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "Socket/Int32TaskSocketAsyncEventArgs", feature = "System+Net+Sockets+Socket+Int32TaskSocketAsyncEventArgs")]
    class Socket_Int32TaskSocketAsyncEventArgs: crate::System::Net::Sockets::Socket_TaskSocketAsyncEventArgs_1<i32>, fields_at = 0xd1 {
        fields {
            pub _wrapExceptionsInIOExceptions: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Sockets+Socket+TaskSocketAsyncEventArgs_1")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "Socket/TaskSocketAsyncEventArgs`1", feature = "System+Net+Sockets+Socket+TaskSocketAsyncEventArgs_1")]
    class Socket_TaskSocketAsyncEventArgs_1<TResult>: crate::System::Net::Sockets::SocketAsyncEventArgs {
        fields {
            pub _builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder_1<TResult>,
            pub _accessed: bool,
        }
        methods {
            inst fn GetCompletionResponsibility(responsibleForReturningToPool: __il::ByRefMut<bool>) -> crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder_1<TResult>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Sockets+Socket+WSABUF")]
cordl_type! {
    #[il2cpp("System.Net.Sockets", "Socket/WSABUF", feature = "System+Net+Sockets+Socket+WSABUF")]
    struct Socket_WSABUF {
        fields {
            pub len: i32,
            pub buf: crate::System::IntPtr,
        }
    }
}
