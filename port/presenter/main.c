#include <psp2/ctrl.h>
#include <psp2/gxm.h>
#include <psp2/kernel/processmgr.h>
#include <psp2/kernel/threadmgr.h>
#include <vitaGL.h>

/* The game draws into a 512x448 GS buffer (ccSystem::SetScreenMode). The Vita
 * screen is 960x544. This shell letterboxes that buffer and locks 30 fps.
 * It does not read the disc yet. */
#define SCREEN_W 960
#define SCREEN_H 544
#define GAME_W 512
#define GAME_H 448
#define FRAME_US (1000000 / 30)

int main(void) {
  const int origin_x = (SCREEN_W - GAME_W) / 2;
  const int origin_y = (SCREEN_H - GAME_H) / 2;
  SceCtrlData pad;

  vglInitExtended(0x800000, SCREEN_W, SCREEN_H, 0x8000000, SCE_GXM_MULTISAMPLE_NONE);
  sceCtrlSetSamplingMode(SCE_CTRL_MODE_ANALOG);

  glMatrixMode(GL_PROJECTION);
  glLoadIdentity();
  glOrtho(0, SCREEN_W, SCREEN_H, 0, -1, 1);
  glMatrixMode(GL_MODELVIEW);
  glLoadIdentity();
  glDisable(GL_DEPTH_TEST);

  for (;;) {
    sceCtrlPeekBufferPositive(0, &pad, 1);
    if (pad.buttons & SCE_CTRL_START) {
      break;
    }

    glClearColor(0.02f, 0.02f, 0.03f, 1.0f);
    glClear(GL_COLOR_BUFFER_BIT);

    glColor3f(0.10f, 0.28f, 0.22f);
    glBegin(GL_QUADS);
    glVertex2i(origin_x, origin_y);
    glVertex2i(origin_x + GAME_W, origin_y);
    glVertex2i(origin_x + GAME_W, origin_y + GAME_H);
    glVertex2i(origin_x, origin_y + GAME_H);
    glEnd();

    vglSwapBuffers(GL_FALSE);
    sceKernelDelayThread(FRAME_US);
  }

  sceKernelExitProcess(0);
  return 0;
}
