// SanForge classic SA-MP compatibility include (v1 slice)
// Original declarations for the standard SA-MP 0.3.7 natives used by SanForge exports.
// Future stages extend this compatibility layer with more natives/constants.
#if defined _SF_a_samp_included
    #endinput
#endif
#define _SF_a_samp_included

#pragma rational Float

forward OnGameModeInit();
forward OnGameModeExit();

native CreateObject(modelid, Float:x, Float:y, Float:z, Float:rx, Float:ry, Float:rz);
native AddStaticVehicleEx(modelid, Float:x, Float:y, Float:z, Float:angle, color1, color2, respawn_delay, bool:addsiren = false);
native AddPlayerClass(skin, Float:x, Float:y, Float:z, Float:angle, weapon1, ammo1, weapon2, ammo2, weapon3, ammo3);
native SetGameModeText(const text[]);
native print(const string[]);
