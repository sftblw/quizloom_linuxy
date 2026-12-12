# 2차 핵심 요약표

시험 과목은 **리눅스 운영 및 관리**, **리눅스 활용**이다. 아래는 공식 출제범위를 바탕으로 뽑은 복습 순서이며, 이번 회차 출제 예측이 아니다.[2]

## 1. 운영 및 관리

### 파일, 권한, 파일시스템

| 구분 | 핵심 |
|---|---|
| 권한 읽기 | `r=4, w=2, x=1`. `chmod 640 file` → 소유자 `rw-` / 그룹 `r--` / 기타 `---`. `chown user:group file`은 소유자·그룹, `chgrp group file`은 그룹만 바꾼다. |
| `umask` | 뺄셈이 아니라 비트 제거(`base & ~mask`). 일반적인 생성 요청 모드 `0666/0777`에 `027`을 적용하면 파일 `0640`, 디렉터리 `0750`. 이미 존재하는 파일 권한은 안 바뀐다. ACL이나 프로그램이 요청한 모드에 따라 실제 결과가 달라질 수 있다. |
| 디렉터리 권한 | `r`은 이름 목록, `x`는 경로 탐색, `w`는 엔트리 수정. 파일 삭제는 보통 **부모 디렉터리**의 `w+x`가 핵심이며 sticky bit 등의 제약을 받는다. |
| 특수 비트 | setuid `4xxx`, setgid `2xxx`, sticky `1xxx`. setgid 디렉터리는 새 항목에 그룹 상속, sticky 공유 디렉터리는 삭제·이름 변경 제한. |
| inode와 링크 | inode는 파일 메타데이터와 데이터 참조를 관리한다. 파일명은 디렉터리 엔트리에 있다. 하드 링크는 같은 inode를 참조하며 파일시스템을 넘지 못한다. 심볼릭 링크는 경로를 저장하므로 끊긴 링크가 될 수 있다.[8] |
| FD와 삭제 | 기본 FD는 `0` 표준입력, `1` 표준출력, `2` 표준오류. 마지막 경로를 삭제해도 열린 FD가 남으면 그 프로세스는 파일 내용을 계속 읽을 수 있다.[28] |
| 디스크 확인 | `df -h`: 파일시스템 여유/사용량. `df -i`: inode 수. `du -sh DIR`: 해당 트리의 디스크 사용량. `lsblk -f`: 블록 장치와 파일시스템 식별. |
| 마운트 | `/etc/fstab`: 장치 식별자, 마운트 지점, 타입, 옵션, dump, fsck 순서. 마지막 `0`은 검사 안 함, 통상 루트 `1`, 나머지 검사 대상 `2`. `umount` 철자 주의.[7] |
| ext4 / XFS / Btrfs | ext4·XFS는 저널링 파일시스템으로 분류. ext 계열 검사 `e2fsck`, XFS 복구 `xfs_repair`. Btrfs는 CoW 기반이며 서브볼륨·스냅샷을 제공한다. 같은 저장장치에 둔 스냅샷만으로 별도 백업을 대신하지 않는다.[10][20] |

### 셸과 리다이렉션

- **Bash 로그인 셸**: `/etc/profile` 다음으로 `~/.bash_profile`, `~/.bash_login`, `~/.profile` 중 처음 읽을 수 있는 것 하나. **대화형 비로그인**: `~/.bashrc`. 로그인 파일이 `.bashrc`를 직접 부르는 것은 별도 설정이다.[28]
- `name=value`는 셸 변수, `export name`은 자식 프로세스 환경에도 넘긴다. 작은따옴표는 변수 확장을 막고, 큰따옴표는 변수 확장을 허용하되 결과의 단어 분리·글로빙을 막는다.[28]
- `>` 덮어쓰기, `>>` 추가, `2>` 표준오류, `2>&1` 표준오류를 **그 시점의** 표준출력에 연결. `cmd >all 2>&1`과 `cmd 2>&1 >all`은 다르다. 보통 `|`는 표준출력만 다음 명령에 넘긴다.[28]
- `uniq`는 기본적으로 **연속한** 동일 행만 합친다. 전체 입력에서 중복을 제거할 때 `sort | uniq` 또는 `sort -u`. `uniq -c`는 연속 그룹의 횟수, `-d`는 중복 그룹만 출력한다.[29]

### 프로세스 / 에디터 / 패키지 / 장치

| 주제 | 헷갈리는 짝 |
|---|---|
| 프로세스 | `ps`는 스냅샷, `top`은 갱신. `jobs`는 현재 셸 작업. `Ctrl+Z`는 보통 일시정지, `bg %1`은 백그라운드 재개, `fg %1`은 포그라운드 재개.[6][28] |
| 시그널과 우선순위 | `kill PID` 기본 `SIGTERM`(정리 기회를 줄 수 있음), `kill -KILL PID` 강제 종료. `SIGKILL`과 `SIGSTOP`은 포착·무시할 수 없다. nice 값이 클수록 보통 CPU 스케줄링 우선순위가 낮아진다.[6][9] |
| vi | `i` 입력, `Esc` 일반 모드, `:wq` 저장 후 종료, `:q!` 변경 버리고 종료, `/패턴` 전방 검색, `n` 다음 일치, `dd` 한 줄 삭제.[22] |
| `tar` | `-c` 생성, `-t` 목록, `-x` 풀기, `-f` 아카이브 경로, `-z` gzip, `-j` bzip2, `-J` xz. 예: `tar -tzf backup.tar.gz`는 목록만 본다.[23] |
| Debian 계열 | `dpkg -i a.deb` 로컬 설치, `dpkg -l` 설치 상태 조회, `dpkg -L pkg` 설치 파일 목록. `apt update`는 목록 갱신, `apt upgrade`는 설치된 패키지 업그레이드.[6] |
| RPM 계열 | `rpm -q pkg` 설치 여부, `rpm -qa` 전체 조회, `rpm -ql pkg` 설치 파일 목록, `rpm -qf /path` 파일 소유 패키지. DNF/YUM은 저장소와 의존성을 다루는 상위 도구. 시험의 구형 YUM 표기를 실제 배포판의 DNF와 구분한다. |
| 장치와 인쇄 | `lspci` PCI, `lsusb` USB, `lsmod` 로드된 모듈, `modprobe` 의존성 포함 모듈 로드. CUPS에서 `lp FILE` 제출, `lpstat` 조회, `cancel ID` 취소.[15] |
| 부팅 | 일반적으로 펌웨어 → 부트로더(GRUB 등) → 커널·초기 RAM 파일시스템 → PID 1. GRUB 메뉴는 커널 선택·부트 파라미터 설정에 쓰며, 부팅 뒤 서비스 관리 도구인 `systemctl`과 역할이 다르다.[6] |

## 2. 활용

### X 윈도와 네트워크

- **X 서버**는 화면과 입력 장치를 관리하고, **X 클라이언트**는 창을 띄우는 앱이다. 앱이 원격에서 돌아가도 눈앞 모니터를 관리하는 쪽이 X 서버다. `DISPLAY=:0`은 로컬 디스플레이 번호 0을 가리키는 예. Wayland는 별도 프로토콜이다.[14]
- `ip addr`: 인터페이스 주소. `ip link`: 링크. `ip route`: 라우팅. `ss -lnt`: 리스닝 TCP를 숫자로 표시. 옛 기출 `ifconfig`·`route`·`netstat`는 역할을 비교해서 기억한다.[6][13]
- **ARP**는 로컬 링크에서 IPv4 주소에 대응하는 링크 계층 주소를 알아낸다. 다른 네트워크로 보낼 때는 보통 다음 홉(게이트웨이)의 주소를 알아낸다. DNS와 다르다. IPv6 주소 해석은 보통 Neighbor Discovery를 쓴다.[25]
- **DHCPv4** 초기 할당 흐름: Discover → Offer → Request → ACK. UDP 서버 `67`, 클라이언트 `68`.[24] **DNS**는 UDP와 TCP 모두 `53`; 일반 질의에서 UDP가 흔하지만 TCP도 쓴다.[12]

| 서비스 | 기본 포트·전송 |
|---|---|
| SSH / Telnet | TCP 22 / 23 |
| FTP | 제어 TCP 21. TCP 20은 전통적 능동 모드 데이터이며, 수동 모드는 협상된 포트 사용 |
| SMTP / 제출 / POP3 / IMAP | TCP 25 / 587 / 110 / 143 |
| HTTP / HTTPS | 전통적 HTTP TCP 80 / HTTPS TCP 443. HTTP/3은 QUIC(UDP)를 사용한다는 점과 구분 |
| DNS / DHCPv4 / NTP | TCP·UDP 53 / UDP 67·68 / 보통 UDP 123 |

포트 표는 표준 등록 또는 대표 기본값이며 실제 서비스는 설정에 따라 달라질 수 있다.[12]

### 응용 분야

| 구분 | 설명 |
|---|---|
| 가상 머신 vs 컨테이너 | VM은 게스트 OS와 커널을 운영하는 모델. 일반 Linux 컨테이너는 호스트 커널을 공유하고 프로세스를 분리한다.[33] |
| NFS / SMB | 네트워크 파일 공유. NFS는 유닉스 계열에서 흔하고, SMB는 Windows 파일 공유 및 Samba 연동에서 자주 등장한다.[6] |
| 임베디드 / 클러스터 | 임베디드는 장치에 특화된 컴퓨팅, 클러스터는 여러 노드를 묶어 가용성·성능 등을 얻는 구조. 용어 문제는 목표와 사례를 짝지어 푼다. |

## 참고 자료

- [2] https://manager.ihd.or.kr/introducesubject1.do — KAIT 과목·출제기준·합격기준
- [6] https://www.debian.org/doc/manuals/debian-reference — Debian Reference
- [7] https://man7.org/linux/man-pages/man5/fstab.5.html — util-linux fstab(5)
- [8] https://man7.org/linux/man-pages/man7/inode.7.html — Linux man-pages inode(7)
- [9] https://man7.org/linux/man-pages/man7/signal.7.html — Linux man-pages signal(7)
- [10] https://man7.org/linux/man-pages/man5/fs.5.html — Linux man-pages filesystems(5)
- [12] https://www.iana.org/assignments/service-names-port-numbers/service-names-port-numbers.xhtml — IANA 포트 레지스트리
- [13] https://www.man7.org/linux/man-pages/man8/ip-route.8%40%40iproute2.html — iproute2 ip-route(8)
- [14] https://www.x.org/guide/concepts — X.Org X Window System Concepts
- [15] https://openprinting.github.io/cups/doc/options.html — OpenPrinting CUPS 인쇄 명령
- [20] https://www.kernel.org/doc/html/latest/filesystems/index.html — Linux kernel 파일시스템 문서
- [22] https://man7.org/linux/man-pages/man1/vi.1p.html — POSIX vi(1p)
- [23] https://man7.org/linux/man-pages/man1/tar.1.html — GNU tar(1)
- [24] https://www.rfc-editor.org/rfc/rfc2131 — RFC 2131 DHCP
- [25] https://www.rfc-editor.org/rfc/rfc826 — RFC 826 ARP
- [28] https://man7.org/linux/man-pages/man1/bash.1.html — GNU Bash 매뉴얼 (man-pages 미러)
- [29] https://man7.org/linux/man-pages/man1/uniq.1.html — GNU coreutils uniq(1)
- [33] https://docs.docker.com/get-started/docker-concepts/the-basics/what-is-a-container — Docker 컨테이너 공식 설명
