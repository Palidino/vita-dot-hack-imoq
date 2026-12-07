cmake_minimum_required(VERSION 3.16)

if(NOT DEFINED CMAKE_TOOLCHAIN_FILE)
  if(DEFINED ENV{VITASDK})
    set(CMAKE_TOOLCHAIN_FILE "$ENV{VITASDK}/share/vita.toolchain.cmake" CACHE PATH "toolchain file")
  else()
    message(FATAL_ERROR "Define VITASDK before configuring the presenter.")
  endif()
endif()

project(infection_presenter C)
include("${VITASDK}/share/vita.cmake" REQUIRED)

set(VITA_APP_NAME "Infection")
set(VITA_TITLEID "DHACK0001")
set(VITA_VERSION "01.00")
set(CMAKE_C_FLAGS "${CMAKE_C_FLAGS} -Wall -O2")
set(VITA_MKSFOEX_FLAGS "${VITA_MKSFOEX_FLAGS} -d PARENTAL_LEVEL=1")

set(FRAME_MESH "${CMAKE_CURRENT_BINARY_DIR}/frame.pfr2")
set(FRAME_OBJ "${CMAKE_CURRENT_BINARY_DIR}/frame_pfr2.o")
set(PINEY "${CMAKE_SOURCE_DIR}/../../.src/piney_apples")
add_custom_command(
  OUTPUT "${FRAME_OBJ}"
  COMMAND ${CMAKE_COMMAND} -E env "PATH=$ENV{HOME}/.cargo/bin:$ENV{PATH}"
          cargo run --quiet --release --manifest-path "${PINEY}/Cargo.toml"
          -p piney-toppage --example toppage_shot --
          --iso "${CMAKE_SOURCE_DIR}/../../disc/infection.iso"
          --frames 90
          --mesh "${FRAME_MESH}"
          --out "${CMAKE_CURRENT_BINARY_DIR}/toppage.png"
  COMMAND ${CMAKE_COMMAND} -E chdir "${CMAKE_CURRENT_BINARY_DIR}"
          "$ENV{VITASDK}/bin/arm-vita-eabi-objcopy" -I binary -O elf32-littlearm -B arm
          frame.pfr2 frame_pfr2.o
  DEPENDS "${CMAKE_SOURCE_DIR}/../../disc/infection.iso"
  WORKING_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}"
  VERBATIM
)
set_source_files_properties("${FRAME_OBJ}" PROPERTIES EXTERNAL_OBJECT TRUE GENERATED TRUE)
add_executable(${PROJECT_NAME} main.c "${FRAME_OBJ}")
target_link_libraries(${PROJECT_NAME}
  vitaGL
  vitashark
  SceShaccCgExt
  mathneon
  taihen_stub
  SceAppMgr_stub
  SceAppUtil_stub
  SceAudio_stub
  SceCtrl_stub
  SceCommonDialog_stub
  SceDisplay_stub
  SceGxm_stub
  SceKernelDmacMgr_stub
  SceShaccCg_stub
  SceSysmodule_stub
  SceTouch_stub
  ScePower_stub
  SceKernelThreadMgr_stub
  stdc++
  m
)

vita_create_self(${PROJECT_NAME}.self ${PROJECT_NAME})
vita_create_vpk(${PROJECT_NAME}.vpk ${VITA_TITLEID} ${PROJECT_NAME}.self
  VERSION ${VITA_VERSION}
  NAME ${VITA_APP_NAME}
)
