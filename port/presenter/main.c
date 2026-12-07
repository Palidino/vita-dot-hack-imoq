#include <psp2/ctrl.h>
#include <psp2/gxm.h>
#include <psp2/kernel/processmgr.h>
#include <psp2/kernel/threadmgr.h>
#include <vitaGL.h>

/* The game draws into a 512x448 GS buffer. This presenter letterboxes that
 * buffer on the 960x544 Vita screen and locks 30 fps. The buffer is
 * title1.cmp's TEX_xgttit00, the Infection logo, expanded like piney-data
 * and centered on black. vitaGL stands in for piney-gs. */
#define SCREEN_W 960
#define SCREEN_H 544
#define GAME_W 512
#define GAME_H 448
#define FRAME_US (1000000 / 30)

extern const uint32_t game_tex_w;
extern const uint32_t game_tex_h;
extern const uint8_t game_tex_rgba[];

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
  glEnable(GL_TEXTURE_2D);
  glEnable(GL_BLEND);
  glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);

  GLuint texture = 0;
  glGenTextures(1, &texture);
  glBindTexture(GL_TEXTURE_2D, texture);
  glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
  glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
  glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, (GLsizei)game_tex_w, (GLsizei)game_tex_h, 0, GL_RGBA,
               GL_UNSIGNED_BYTE, game_tex_rgba);

  const int tex_x = origin_x + (GAME_W - (int)game_tex_w) / 2;
  const int tex_y = origin_y + (GAME_H - (int)game_tex_h) / 2;

  for (;;) {
    sceCtrlPeekBufferPositive(0, &pad, 1);
    if (pad.buttons & SCE_CTRL_START) {
      break;
    }

    glClearColor(0.02f, 0.02f, 0.03f, 1.0f);
    glClear(GL_COLOR_BUFFER_BIT);

    glColor4f(1.0f, 1.0f, 1.0f, 1.0f);
    glBegin(GL_QUADS);
    glTexCoord2f(0.0f, 0.0f);
    glVertex2i(tex_x, tex_y);
    glTexCoord2f(1.0f, 0.0f);
    glVertex2i(tex_x + (int)game_tex_w, tex_y);
    glTexCoord2f(1.0f, 1.0f);
    glVertex2i(tex_x + (int)game_tex_w, tex_y + (int)game_tex_h);
    glTexCoord2f(0.0f, 1.0f);
    glVertex2i(tex_x, tex_y + (int)game_tex_h);
    glEnd();

    vglSwapBuffers(GL_FALSE);
    sceKernelDelayThread(FRAME_US);
  }

  sceKernelExitProcess(0);
  return 0;
}
