// Modified by Team 又是内核 (2026) from Starry-OS/StarryOS at 2e075acc (Apache-2.0; see LICENSE and NOTICE).
use core::mem::{offset_of, size_of, size_of_val};

use axerrno::{AxError, AxResult, LinuxError};
use axnet::options::{Configurable, GetSocketOption, Ipv4MulticastGroup, SetSocketOption};
use axtask::current;
use linux_raw_sys::{
    general::CAP_NET_ADMIN,
    net::{SOL_ICMPV6, SOL_IPV6, SOL_SOCKET, SOL_UDP, socklen_t},
};

use crate::{
    file::{FileLike, Socket},
    mm::{UserConstPtr, UserPtr},
    task::AsThread,
};

const ICMP6_FILTER: u32 = 1;

fn ipv6_recv_option(level: u32, name: u32) -> Option<axnet::raw::RecvControl> {
    use axnet::raw::RecvControl as R;
    use linux_raw_sys::net::*;

    if level != SOL_IPV6 {
        return None;
    }
    Some(match name {
        IPV6_RECVPKTINFO => R::PacketInfo,
        IPV6_RECVHOPLIMIT => R::HopLimit,
        IPV6_RECVTCLASS => R::TrafficClass,
        IPV6_RECVRTHDR => R::Routing,
        IPV6_RECVHOPOPTS => R::HopOptions,
        IPV6_RECVDSTOPTS => R::DestOptions,
        IPV6_2292PKTINFO => R::OldPacketInfo,
        IPV6_2292HOPLIMIT => R::OldHopLimit,
        IPV6_2292RTHDR => R::OldRouting,
        IPV6_2292HOPOPTS => R::OldHopOptions,
        IPV6_2292DSTOPTS => R::OldDestOptions,
        _ => return None,
    })
}

const PROTO_TCP: u32 = linux_raw_sys::net::IPPROTO_TCP as u32;

const PROTO_IP: u32 = linux_raw_sys::net::IPPROTO_IP as u32;

fn getsockopt_level_supported(socket: &axnet::Socket, level: u32) -> bool {
    match socket {
        axnet::Socket::Tcp(_) => matches!(level, SOL_SOCKET | PROTO_IP | PROTO_TCP),
        axnet::Socket::Udp(_) => matches!(level, SOL_SOCKET | PROTO_IP | SOL_UDP),
        axnet::Socket::RawV6(_) => matches!(level, SOL_SOCKET | SOL_IPV6 | SOL_ICMPV6),
        _ => level == SOL_SOCKET,
    }
}
fn parse_multicast_group(
    optval: UserConstPtr<u8>,
    optlen: socklen_t,
) -> AxResult<Ipv4MulticastGroup> {
    use linux_raw_sys::net::{AF_INET, group_req, sockaddr_in};

    let required = size_of::<group_req>();
    if (optlen as usize) < required {
        return Err(AxError::InvalidInput);
    }
    let request = optval.get_as_slice(required)?;
    let group_offset = offset_of!(group_req, gr_group);
    let family_offset = group_offset + offset_of!(sockaddr_in, sin_family);
    let address_offset = group_offset + offset_of!(sockaddr_in, sin_addr);
    let family = u16::from_ne_bytes(
        request[family_offset..family_offset + size_of::<u16>()]
            .try_into()
            .map_err(|_| AxError::InvalidInput)?,
    );
    if family != AF_INET as u16 {
        return Err(AxError::from(LinuxError::EAFNOSUPPORT));
    }
    let address: [u8; 4] = request[address_offset..address_offset + 4]
        .try_into()
        .map_err(|_| AxError::InvalidInput)?;

    Ok(Ipv4MulticastGroup {
        interface_index: u32::from_ne_bytes(
            request[..size_of::<u32>()]
                .try_into()
                .map_err(|_| AxError::InvalidInput)?,
        ),
        group: core::net::Ipv4Addr::from(address),
    })
}

mod conv {
    use axerrno::{AxError, AxResult};
    use axnet::options::UnixCredentials;
    use linux_raw_sys::{general::timeval, net::ucred};

    use crate::time::TimeValueLike;

    pub struct Int<T>(T);

    impl<T: TryFrom<i32> + TryInto<i32>> Int<T> {
        pub fn sys_to_rust(val: i32) -> AxResult<T> {
            T::try_from(val).map_err(|_| AxError::InvalidInput)
        }

        pub fn rust_to_sys(val: T) -> AxResult<i32> {
            val.try_into().map_err(|_| AxError::InvalidInput)
        }
    }

    pub struct Uint<T>(T);

    impl<T: TryFrom<u32> + TryInto<u32>> Uint<T> {
        pub fn sys_to_rust(val: u32) -> AxResult<T> {
            T::try_from(val).map_err(|_| AxError::InvalidInput)
        }

        pub fn rust_to_sys(val: T) -> AxResult<u32> {
            val.try_into().map_err(|_| AxError::InvalidInput)
        }
    }

    pub struct IntBool;

    impl IntBool {
        pub fn sys_to_rust(val: i32) -> AxResult<bool> {
            Ok(val != 0)
        }

        pub fn rust_to_sys(val: bool) -> AxResult<i32> {
            Ok(val as _)
        }
    }

    pub struct Duration;

    impl Duration {
        pub fn sys_to_rust(val: timeval) -> AxResult<core::time::Duration> {
            val.try_into_time_value()
        }

        pub fn rust_to_sys(val: core::time::Duration) -> AxResult<timeval> {
            Ok(timeval::from_time_value(val))
        }
    }

    pub struct Ucred;

    impl Ucred {
        pub fn sys_to_rust(val: ucred) -> AxResult<UnixCredentials> {
            Ok(UnixCredentials {
                pid: val.pid,
                uid: val.uid,
                gid: val.gid,
            })
        }

        pub fn rust_to_sys(val: UnixCredentials) -> AxResult<ucred> {
            Ok(ucred {
                pid: val.pid,
                uid: val.uid,
                gid: val.gid,
            })
        }
    }
}

macro_rules! call_dispatch {
    ($dispatch:ident, $pat:expr) => {{
        use conv::*;
        use linux_raw_sys::net::*;

        call_dispatch! {
            $dispatch, $pat,
            (SOL_SOCKET, SO_REUSEADDR) => ReuseAddress as IntBool,
            (SOL_SOCKET, SO_ERROR) => Error,
            (SOL_SOCKET, SO_DONTROUTE) => DontRoute as IntBool,
            (SOL_SOCKET, SO_SNDBUF) => SendBuffer as Int<usize>,
            (SOL_SOCKET, SO_SNDBUFFORCE) => SendBufferForce as Uint<usize>,
            (SOL_SOCKET, SO_RCVBUF) => ReceiveBuffer as Int<usize>,
            (SOL_SOCKET, SO_RCVBUFFORCE) => ReceiveBufferForce as Uint<usize>,
            (SOL_SOCKET, SO_KEEPALIVE) => KeepAlive as IntBool,
            (SOL_SOCKET, SO_OOBINLINE) => OobInline as IntBool,
            (SOL_SOCKET, SO_RCVTIMEO) => ReceiveTimeout as Duration,
            (SOL_SOCKET, SO_SNDTIMEO) => SendTimeout as Duration,
            (SOL_SOCKET, SO_PASSCRED) => PassCredentials as IntBool,
            (SOL_SOCKET, SO_PEERCRED) => PeerCredentials as Ucred,

            (PROTO_TCP, TCP_NODELAY) => NoDelay as IntBool,
            (PROTO_TCP, TCP_MAXSEG) => MaxSegment as Int<usize>,
            (PROTO_TCP, TCP_INFO) => TcpInfo,

            (PROTO_IP, IP_TTL) => Ttl as Int<u8>,
            (PROTO_IP, IP_MULTICAST_ALL) => MulticastAll as IntBool,
            (SOL_IPV6, IPV6_CHECKSUM) => Ipv6Checksum,
            (SOL_ICMPV6, ICMP6_FILTER) => Icmp6Filter,
        }
    }};
    ($dispatch:ident, $in:expr, $($pat:pat => $which:ident $(as $conv:ty)?),* $(,)?) => {
        match $in {
            $(
                $pat => {
                    dispatch!($which $(as $conv)?);
                }
            )*
            _ => return Err(AxError::from(LinuxError::ENOPROTOOPT)),
        }
    }
}

pub fn sys_getsockopt(
    fd: i32,
    level: u32,
    optname: u32,
    optval: UserPtr<u8>,
    optlen: UserPtr<socklen_t>,
) -> AxResult<isize> {
    let optlen = optlen.get_as_mut()?;
    let len = *optlen;
    if len > i32::MAX as socklen_t {
        return Err(AxError::InvalidInput);
    }
    debug!(
        "sys_getsockopt <= fd: {}, level: {}, optname: {}, optval: {:?}, optlen: {}",
        fd,
        level,
        optname,
        optval.address(),
        optlen,
    );

    fn get<'a, T: 'static>(val: UserPtr<u8>, len: socklen_t) -> AxResult<&'a mut T> {
        if (len as usize) < size_of::<T>() {
            return Err(AxError::InvalidInput);
        }
        val.cast().get_as_mut()
    }

    let socket = Socket::from_fd(fd)?;
    if !getsockopt_level_supported(&socket.0, level) {
        return Err(AxError::from(LinuxError::EOPNOTSUPP));
    }
    if let (axnet::Socket::RawV6(raw), Some(option)) = (&socket.0, ipv6_recv_option(level, optname))
    {
        let value = raw.recv_control(option) as i32;
        let out = get::<i32>(optval, len)?;
        *out = value;
        *optlen = size_of::<i32>() as socklen_t;
        return Ok(0);
    }
    macro_rules! dispatch {
        ($which:ident) => {
            let mut val = Default::default();
            socket.get_option(GetSocketOption::$which(&mut val))?;
            let out = get(optval, len)?;
            *out = val;
            *optlen = size_of_val(out) as socklen_t;
        };
        ($which:ident as $conv:ty) => {
            let mut val = Default::default();
            socket.get_option(GetSocketOption::$which(&mut val))?;
            let sys_val = <$conv>::rust_to_sys(val)?;
            let out = get(optval, len)?;
            *out = sys_val;
            *optlen = size_of_val(out) as socklen_t;
        };
    }
    call_dispatch!(dispatch, (level, optname));

    Ok(0)
}

pub fn sys_setsockopt(
    fd: i32,
    level: u32,
    optname: u32,
    optval: UserConstPtr<u8>,
    optlen: socklen_t,
) -> AxResult<isize> {
    debug!(
        "sys_setsockopt <= fd: {}, level: {}, optname: {}, optval: {:?}, optlen: {}",
        fd,
        level,
        optname,
        optval.address(),
        optlen
    );
    if optlen > i32::MAX as socklen_t {
        return Err(AxError::InvalidInput);
    }

    fn get<'a, T: 'static>(val: UserConstPtr<u8>, len: socklen_t) -> AxResult<&'a T> {
        if (len as usize) < size_of::<T>() {
            return Err(AxError::InvalidInput);
        }
        val.cast().get_as_ref()
    }

    let socket = Socket::from_fd(fd)?;
    if let (axnet::Socket::RawV6(raw), Some(option)) = (&socket.0, ipv6_recv_option(level, optname))
    {
        raw.set_recv_control(option, *get::<i32>(optval, optlen)? != 0);
        return Ok(0);
    }
    macro_rules! dispatch {
        ($which:ident) => {
            socket.set_option(SetSocketOption::$which(get(optval, optlen)?))?;
        };
        ($which:ident as $conv:ty) => {
            let mut val = <$conv>::sys_to_rust(*get(optval, optlen)?)?;
            socket.set_option(SetSocketOption::$which(&mut val))?;
        };
    }
    match (level, optname) {
        (PROTO_IP, linux_raw_sys::net::MCAST_JOIN_GROUP) => {
            let group = parse_multicast_group(optval, optlen)?;
            socket.set_option(SetSocketOption::JoinMulticastGroup(&group))?;
        }
        (PROTO_IP, linux_raw_sys::net::MCAST_LEAVE_GROUP) => {
            let group = parse_multicast_group(optval, optlen)?;
            socket.set_option(SetSocketOption::LeaveMulticastGroup(&group))?;
        }
        (SOL_SOCKET, linux_raw_sys::net::SO_SNDBUFFORCE)
        | (SOL_SOCKET, linux_raw_sys::net::SO_RCVBUFFORCE) => {
            let task = current();
            let proc = &task.as_thread().proc_data;
            if proc.credentials().effective_uid != 0
                || proc.capabilities().effective[0] & (1 << CAP_NET_ADMIN) == 0
            {
                return Err(AxError::from(LinuxError::EPERM));
            }
            let val = conv::Uint::<usize>::sys_to_rust(*get(optval, optlen)?)?;
            if optname == linux_raw_sys::net::SO_SNDBUFFORCE {
                socket.set_option(SetSocketOption::SendBufferForce(&val))?;
            } else {
                socket.set_option(SetSocketOption::ReceiveBufferForce(&val))?;
            }
        }
        _ => call_dispatch!(dispatch, (level, optname)),
    }

    Ok(0)
}
