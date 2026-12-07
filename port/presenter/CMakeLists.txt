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

set(GAME_TEX_C "${CMAKE_CURRENT_BINARY_DIR}/game_texture.c")
add_custom_command(
  OUTPUT "${GAME_TEX_C}"
  COMMAND python3 "${CMAKE_SOURCE_DIR}/../../tools/ccsf_texture.py"
          "${CMAKE_SOURCE_DIR}/../../disc/infection.iso"
          --member title1.cmp
          --texture TEX_xgttit00
          --frame 512x448
          --c "${GAME_TEX_C}"
  DEPENDS
    "${CMAKE_SOURCE_DIR}/../../tools/ccsf_texture.py"
    "${CMAKE_SOURCE_DIR}/../../disc/infection.iso"
  VERBATIM
)
add_executable(${PROJECT_NAME} main.c "${GAME_TEX_C}")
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
