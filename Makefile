# SUMMARY: Polyglot orchestrator for C/C++/HIP/Rust components with strict LTO, ROCm integration, and SIMD support.

CC = clang
CXX = clang++
HIPCC = hipcc
CARGO = cargo

CFLAGS = -O3 -flto -fPIC -D__HIP_PLATFORM_AMD__
HIPFLAGS = -O3 --offload-arch=native -fPIC -D__HIP_PLATFORM_AMD__

# Architectural branching
UNAME_M := $(shell uname -m)
ifeq ($(UNAME_M),x86_64)
	CFLAGS += -march=native
else ifeq ($(UNAME_M),aarch64)
	CFLAGS += -mcpu=native
endif

NUCLEUS_SRC_HIP = $(wildcard src/nucleus/*.hip)
NUCLEUS_OBJ_HIP = $(NUCLEUS_SRC_HIP:.hip=.hip.o)

NUCLEUS_SRC_CPP = src/nucleus/simd_fallback.cpp
NUCLEUS_OBJ_CPP = $(NUCLEUS_SRC_CPP:.cpp=.o)

PULSE_SRC_C = $(wildcard src/pulse/*.c)
PULSE_OBJ_C = $(PULSE_SRC_C:.c=.c.o)

.PHONY: all build prod setup clean test-env nucleus

all: build

build: nucleus
	$(CARGO) build --release

prod: build
	@echo "[SYS] Applying industrial-grade post-build hardening..."
	strip target/release/sat-kinetic
	./scripts/harden.sh target/release/sat-kinetic
	@echo "[SYS] Hardening complete. Target ready for secure deployment."

nucleus: $(NUCLEUS_OBJ_HIP) $(NUCLEUS_OBJ_CPP) $(PULSE_OBJ_C)
	mkdir -p target/release
	ar rcs target/release/libnucleus.a $(NUCLEUS_OBJ_HIP) $(NUCLEUS_OBJ_CPP) $(PULSE_OBJ_C)

%.hip.o: %.hip
	$(HIPCC) $(HIPFLAGS) -c $< -o $@

%.o: %.cpp
	$(CXX) $(CFLAGS) -c $< -o $@

%.c.o: %.c
	$(HIPCC) $(HIPFLAGS) -c $< -o $@

setup:
	./setup.sh

clean:
	$(CARGO) clean
	rm -rf bin/*
	rm -f src/nucleus/*.o src/nucleus/*.hip.o src/pulse/*.c.o target/release/libnucleus.a

test-env:
	@echo "[SYS] Testing hardware environment..."
	@$(CC) --version
	@$(CARGO) --version
	@echo "[SYS] Environment testing complete."