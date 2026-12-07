#include <psp2/ctrl.h>
#include <psp2/gxm.h>
#include <psp2/kernel/processmgr.h>
#include <psp2/kernel/threadmgr.h>
#include <stdint.h>
#include <string.h>
#include <vitaGL.h>

/* Letterboxed 512x448 GS buffer, 30 fps. The picture is one frame of
 * Infection's top page: TopPage::step produced piney-draw Model commands,
 * projected the same way the engine's software GS does, and vitaGL draws
 * those triangles. */
#define SCREEN_W 960
#define SCREEN_H 544
#define FRAME_US (1000000 / 30)

extern const unsigned char _binary_frame_pfr2_start[];
extern const unsigned char _binary_frame_pfr2_end[];

typedef struct {
  const uint8_t *rgba;
  int w;
  int h;
  GLuint id;
} Tex;

typedef struct {
  float x, y, u, v;
  uint8_t r, g, b, a;
} Vert;

typedef struct {
  uint16_t tex;
  uint8_t blend;
  Vert v[3];
} Tri;

static uint16_t ru16(const uint8_t *p) {
  return (uint16_t)(p[0] | (p[1] << 8));
}

static uint32_t ru32(const uint8_t *p) {
  return (uint32_t)p[0] | ((uint32_t)p[1] << 8) | ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static float rf32(const uint8_t *p) {
  float v;
  memcpy(&v, p, 4);
  return v;
}

int main(void) {
  const uint8_t *blob = _binary_frame_pfr2_start;
  const uint8_t *end = _binary_frame_pfr2_end;
  SceCtrlData pad;
  Tex textures[16];
  Tri tris[64];
  int ntex = 0;
  int ntri = 0;
  int frame_w;
  int frame_h;
  int origin_x;
  int origin_y;
  const uint8_t *p;

  if (end - blob < 16 || memcmp(blob, "PFR2", 4) != 0) {
    sceKernelExitProcess(1);
  }
  frame_w = ru16(blob + 4);
  frame_h = ru16(blob + 6);
  p = blob + 14;
  ntex = ru16(blob + 12);
  if (ntex > 16) {
    ntex = 16;
  }
  for (int i = 0; i < ntex; i++) {
    int w = ru16(p + 2);
    int h = ru16(p + 4);
    textures[i].w = w;
    textures[i].h = h;
    textures[i].rgba = p + 6;
    p += 6 + w * h * 4;
  }
  ntri = (int)ru32(p);
  p += 4;
  if (ntri > 64) {
    ntri = 64;
  }
  for (int i = 0; i < ntri; i++) {
    tris[i].tex = ru16(p);
    tris[i].blend = p[2];
    p += 3;
    for (int k = 0; k < 3; k++) {
      tris[i].v[k].x = rf32(p);
      tris[i].v[k].y = rf32(p + 4);
      tris[i].v[k].u = rf32(p + 8);
      tris[i].v[k].v = rf32(p + 12);
      tris[i].v[k].r = p[16];
      tris[i].v[k].g = p[17];
      tris[i].v[k].b = p[18];
      tris[i].v[k].a = p[19];
      p += 20;
    }
  }

  origin_x = (SCREEN_W - frame_w) / 2;
  origin_y = (SCREEN_H - frame_h) / 2;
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
  GLuint ids[16];
  glGenTextures(ntex, ids);
  for (int i = 0; i < ntex; i++) {
    textures[i].id = ids[i];
    glBindTexture(GL_TEXTURE_2D, textures[i].id);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, textures[i].w, textures[i].h, 0, GL_RGBA, GL_UNSIGNED_BYTE,
                 textures[i].rgba);
  }

  for (;;) {
    int blend = -1;
    sceCtrlPeekBufferPositive(0, &pad, 1);
    if (pad.buttons & SCE_CTRL_START) {
      break;
    }
    glClearColor(0.0f, 0.0f, 0.0f, 1.0f);
    glClear(GL_COLOR_BUFFER_BIT);
    for (int i = 0; i < ntri; i++) {
      const Tri *tri = &tris[i];
      int textured = tri->tex < (uint16_t)ntex;
      if (tri->blend != blend) {
        blend = tri->blend;
        if (blend == 1) {
          glBlendFunc(GL_SRC_ALPHA, GL_ONE);
        } else {
          glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        }
      }
      if (textured) {
        glEnable(GL_TEXTURE_2D);
        glBindTexture(GL_TEXTURE_2D, textures[tri->tex].id);
      } else {
        glDisable(GL_TEXTURE_2D);
      }
      glBegin(GL_TRIANGLES);
      for (int k = 0; k < 3; k++) {
        const Vert *v = &tri->v[k];
        float u = 0.0f;
        float tv = 0.0f;
        if (textured && textures[tri->tex].w > 0 && textures[tri->tex].h > 0) {
          u = v->u / (float)textures[tri->tex].w;
          tv = v->v / (float)textures[tri->tex].h;
        }
        glColor4ub(v->r, v->g, v->b, v->a);
        glTexCoord2f(u, tv);
        glVertex2f((float)origin_x + v->x, (float)origin_y + v->y);
      }
      glEnd();
    }
    vglSwapBuffers(GL_FALSE);
    sceKernelDelayThread(FRAME_US);
  }
  sceKernelExitProcess(0);
  return 0;
}
