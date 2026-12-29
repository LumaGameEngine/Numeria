#include <gba.h>
#include <gba_dma.h>
#include <stdio.h>
#include <string.h>
#include "scene_data.h"

#define MODE4_PAGE0 ((volatile uint8_t*)0x06000000)
#define MODE4_PAGE1 ((volatile uint8_t*)0x0600A000)
#define MODE4_BACKBUFFER 0x0010
#define PALETTE_RAM ((volatile uint16_t*)0x05000000)
#define KEY_MASK (KEY_UP|KEY_DOWN|KEY_LEFT|KEY_RIGHT|KEY_A|KEY_B|KEY_START|KEY_SELECT)
#define DOT_COUNT 20

typedef struct { uint8_t x, y; uint8_t collected; } Dot;
static Dot dots[DOT_COUNT] = {
    {8,8,0},{14,6,0},{21,10,0},{29,7,0},{37,11,0},
    {9,17,0},{17,20,0},{25,16,0},{34,21,0},{42,17,0},
    {7,26,0},{15,28,0},{24,25,0},{34,28,0},{43,25,0},
    {12,12,0},{31,13,0},{39,7,0},{24,10,0},{5,22,0}
};
static unsigned player_x=5, player_y=5, npc_x=46, npc_y=5;
static unsigned previous=KEY_MASK, repeat_ticks, dirty=1;
static unsigned vblank_already_waited;
static unsigned back_page=1;
static unsigned paused, palette_mode, dialogue_open;
static unsigned quest_number=1, requested=0, collected=0, quest_active=0;
static char dialogue[64]="Find Mira and press A for a delivery.";
// Render in aligned EWRAM first. GBA VRAM does not support safe byte writes:
// 8-bit stores can be replicated across a halfword and make Mode 4 flicker.
static uint16_t render_buffer[240*160/2] EWRAM_BSS ALIGN(4);
static uint8_t *draw_buffer;

static uint8_t colour_index(uint16_t colour) {
    unsigned r=(colour>>10)&31, g=(colour>>5)&31, b=colour&31;
    return (uint8_t)(((r>>2)<<5)|((g>>2)<<2)|(b>>3));
}

static void initialise_palette(void) {
    for(unsigned i=0;i<256;++i) {
        unsigned r=(i>>5)&7, g=(i>>2)&7, b=i&3;
        PALETTE_RAM[i]=RGB5((r*31+3)/7,(g*31+3)/7,(b*31+1)/3);
    }
}

static void put_pixel(unsigned x,unsigned y,uint16_t colour) {
    if(x<240 && y<160) draw_buffer[y*240+x]=colour_index(colour);
}

static void fill_rect(unsigned x,unsigned y,unsigned width,unsigned height,uint16_t colour) {
    if(x>=240||y>=160) return;
    if(width>240-x) width=240-x;
    if(height>160-y) height=160-y;
    uint8_t index=colour_index(colour);
    for(unsigned row=0;row<height;++row)
        memset((void*)(draw_buffer+(y+row)*240+x),index,width);
}

static void tone(unsigned hz) {
    if (hz<80 || hz>2000) return;
    volatile uint16_t *sweep=(volatile uint16_t*)0x04000060;
    volatile uint16_t *envelope=(volatile uint16_t*)0x04000062;
    volatile uint16_t *frequency=(volatile uint16_t*)0x04000064;
    *sweep=0; *envelope=0xF0A8;
    *frequency=(uint16_t)(0xC000u|((2048u-131072u/hz)&0x7FFu));
}

static void text(unsigned x,unsigned y,const char *s,const uint8_t font[95][7],uint16_t colour) {
    while(*s && x+5<240) {
        unsigned c=(unsigned char)*s++;
        if(c<32 || c>126) c='?';
        for(unsigned gy=0;gy<7;++gy) for(unsigned gx=0;gx<5;++gx)
            if(font[c-32][gy]&(1u<<(4-gx))) put_pixel(x+gx,y+gy,colour);
        x+=6;
    }
}

static unsigned blocked(unsigned x,unsigned y) {
    if(x>=SCENE_W || y>=SCENE_H) return 1;
    unsigned c=scene_glyphs[y*SCENE_W+x];
    return c=='#'||c=='T'||c=='|'||c=='~'||c=='/'||c=='\\'||c=='_';
}

static uint16_t palette_colour(uint16_t colour) {
    if(!palette_mode) return colour;
    unsigned r=(colour>>10)&31,g=(colour>>5)&31,b=colour&31;
    unsigned grey=(r*30+g*59+b*11)/100;
    if(palette_mode==1) return RGB5(grey,grey,grey);
    return RGB5(grey/5,grey,grey/3);
}

static int dot_at(unsigned x,unsigned y) {
    for(unsigned i=0;i<DOT_COUNT;++i)
        if(!dots[i].collected && dots[i].x==x && dots[i].y==y) return (int)i;
    return -1;
}

static void reset_dots(void) {
    for(unsigned i=0;i<DOT_COUNT;++i) dots[i].collected=0;
}

static void interact_mira(void) {
    unsigned distance=(player_x>npc_x?player_x-npc_x:npc_x-player_x)
                     +(player_y>npc_y?player_y-npc_y:npc_y-player_y);
    if(distance>1) { dialogue_open=1; snprintf(dialogue,sizeof(dialogue),"Mira is too far away. Come closer!"); return; }
    dialogue_open=1;
    if(!quest_active) {
        requested=3+((quest_number-1)%4); collected=0; quest_active=1;
        snprintf(dialogue,sizeof(dialogue),"Mira: Bring me %u glowing dots!",requested);
        tone(660);
    } else if(collected>=requested) {
        quest_number++; quest_active=0; collected=0; reset_dots();
        requested=3+((quest_number-1)%4);
        snprintf(dialogue,sizeof(dialogue),"Lovely! Next time bring %u dots.",requested);
        tone(990);
    } else {
        snprintf(dialogue,sizeof(dialogue),"Mira: You have %u of %u dots. Keep going!",collected,requested);
    }
}

static void render(void) {
    // Always draw to the page that is explicitly known to be hidden. Never
    // infer the write target from a display register that is being changed at
    // the same boundary as input-driven rendering.
    draw_buffer=(uint8_t*)render_buffer;
    memset((void*)draw_buffer,colour_index(RGB5(2,3,5)),240*160);
    unsigned ox=(240-SCENE_W*4)/2, oy=(160-SCENE_H*4)/2;
    for(unsigned cy=0;cy<SCENE_H;++cy) for(unsigned cx=0;cx<SCENE_W;++cx) {
        unsigned i=cy*SCENE_W+cx, glyph=scene_glyphs[i];
        int di=dot_at(cx,cy);
        if(cx==npc_x && cy==npc_y) glyph='N';
        if(cx==player_x && cy==player_y) glyph='@';
        if(di>=0) glyph='*';
        uint16_t fg=palette_colour(scene_fg[i]), bg=palette_colour(scene_bg[i]);
        if(di>=0) fg=palette_colour(RGB5(31,25,12));
        for(unsigned py=0;py<4;++py) for(unsigned px=0;px<4;++px) {
            unsigned sy=py*7/4,sx=px*5/4;
            unsigned lit=glyph>=32&&glyph<=126&&(glyph_5x7[glyph-32][sy]&(1u<<(4-sx)));
            put_pixel(ox+cx*4+px,oy+cy*4+py,lit?fg:bg);
        }
    }
    // Compact HUD sits in the top and bottom margins of the GBA viewport.
    fill_rect(0,0,240,14,RGB5(3,5,8));
    text(8,3,"DOT COURIER",glyph_italic_5x7,RGB5(31,31,26));
    if(quest_active) {
        char status[40]; snprintf(status,sizeof(status),"DOTS %u / %u",collected,requested);
        text(130,3,status,glyph_5x7,RGB5(22,29,25));
    } else text(130,3,"FIND MIRA",glyph_5x7,RGB5(22,29,25));
    fill_rect(0,146,240,14,RGB5(3,5,8));
    text(8,150,"D-PAD MOVE  A TALK  START PAUSE",glyph_5x7,RGB5(22,27,31));
    if(dialogue_open) {
        fill_rect(6,112,228,34,RGB5(3,5,9));
        text(12,119,dialogue,glyph_italic_5x7,RGB5(31,31,26));
        text(12,133,"B CLOSE",glyph_5x7,RGB5(31,24,12));
    }
    if(paused) {
        fill_rect(40,58,160,46,RGB5(3,5,9));
        text(96,64,"PAUSED",glyph_italic_5x7,RGB5(31,31,26));
        text(57,78,"START RESUME",glyph_5x7,RGB5(22,27,31));
        text(57,90,"SELECT COLOUR",glyph_5x7,RGB5(31,24,12));
    }
}

static void present(void) {
    render();
    void *backbuffer=back_page?(void*)MODE4_PAGE1:(void*)MODE4_PAGE0;
    dmaCopy(render_buffer,backbuffer,sizeof(render_buffer));
    VBlankIntrWait();
    if(back_page) REG_DISPCNT|=MODE4_BACKBUFFER;
    else REG_DISPCNT&=(uint16_t)~MODE4_BACKBUFFER;
    back_page^=1;
    vblank_already_waited=1;
}

int main(void) {
    irqInit(); irqEnable(IRQ_VBLANK); REG_IME=1; REG_DISPCNT=0;
    initialise_palette();
    memset(render_buffer,0,sizeof(render_buffer));
    dmaCopy(render_buffer,(void*)MODE4_PAGE0,sizeof(render_buffer));
    dmaCopy(render_buffer,(void*)MODE4_PAGE1,sizeof(render_buffer));
    REG_DISPCNT=MODE_4|BG2_ENABLE;
    *(volatile uint16_t*)0x04000084=0x0080;
    *(volatile uint16_t*)0x04000080=0x1177;
    while(1) {
        if(!vblank_already_waited) VBlankIntrWait();
        vblank_already_waited=0;
        scanKeys();
        unsigned down=keysDown(), held=keysHeld();
        if(down&KEY_START) { paused^=1; dirty=1; }
        if(down&KEY_SELECT) { palette_mode=(palette_mode+1)%3; dirty=1; }
        if(paused) { previous=held; if(dirty){present();dirty=0;} continue; }
        if(dialogue_open) {
            if(down&KEY_B) { dialogue_open=0; dirty=1; }
            previous=held; if(dirty){present();dirty=0;} continue;
        }
        unsigned direction=held&(KEY_LEFT|KEY_RIGHT|KEY_UP|KEY_DOWN);
        if(direction!=(previous&(KEY_LEFT|KEY_RIGHT|KEY_UP|KEY_DOWN))) repeat_ticks=0;
        if(direction&&(down||++repeat_ticks>=8)) {
            repeat_ticks=0;
            unsigned nx=player_x,ny=player_y;
            if(held&KEY_LEFT&&player_x) --nx;
            else if(held&KEY_RIGHT&&player_x+1<SCENE_W) ++nx;
            else if(held&KEY_UP&&player_y) --ny;
            else if(held&KEY_DOWN&&player_y+1<SCENE_H) ++ny;
            if(!blocked(nx,ny)&&(nx!=player_x||ny!=player_y)) {
                player_x=nx;player_y=ny;dirty=1;
                int di=dot_at(nx,ny);
                if(di>=0) { dots[di].collected=1;collected++;tone(880); }
            }
        }
        if(down&KEY_A) { interact_mira();dirty=1; }
        previous=held;
        if(dirty) { present(); dirty=0; }
    }
}
