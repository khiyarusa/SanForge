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

// --- SanForge compatibility layer: standard SA-MP 0.3.7 natives used by
// deeper systems. No plugins required for these.
#define MAX_PLAYERS 50
#define MAX_VEHICLES 2000
#define DIALOG_STYLE_MSGBOX 0
#define DIALOG_STYLE_INPUT 1
#define DIALOG_STYLE_LIST 2
#define DIALOG_STYLE_PASSWORD 3
#define DIALOG_STYLE_TABLIST 4
#define DIALOG_STYLE_TABLIST_HEADERS 5
#define PLAYER_STATE_DRIVER 2
#define TextDrawColour TextDrawColor
#define TextDrawBoxColour TextDrawBoxColor
#define PlayerTextDrawColour PlayerTextDrawColor
#define PlayerTextDrawBoxColour PlayerTextDrawBoxColor
#define CP_TYPE_GROUND_NORMAL 0
#define CP_TYPE_GROUND_FINISH 1
#define MAPICON_LOCAL 0
#define MAPICON_GLOBAL 1
#define MAPICON_LOCAL_CHECKPOINT 2
#define MAPICON_GLOBAL_CHECKPOINT 3
#define TEXT_DRAW_FONT_0 0
#define TEXT_DRAW_FONT_1 1
#define TEXT_DRAW_FONT_2 2
#define TEXT_DRAW_FONT_3 3
#define TEXT_DRAW_ALIGN_LEFT 1
#define TEXT_DRAW_ALIGN_CENTER 2
#define TEXT_DRAW_ALIGN_RIGHT 3

native ShowPlayerDialog(playerid, dialogid, style, const title[], const body[], const button1[], const button2[]);
native SendClientMessage(playerid, colour, const message[]);
native SetPlayerPos(playerid, Float:x, Float:y, Float:z);
native SetPlayerInterior(playerid, interiorid);
native SetPlayerHealth(playerid, Float:health);
native SetPlayerArmour(playerid, Float:armour);
native SetPlayerWantedLevel(playerid, level);
native SetPlayerSkin(playerid, skinid);
native SpawnPlayer(playerid);
native IsPlayerConnected(playerid);
native IsPlayerInRangeOfPoint(playerid, Float:range, Float:x, Float:y, Float:z);
native GetPlayerMoney(playerid);
native GivePlayerMoney(playerid, money);
native ResetPlayerMoney(playerid);
native GetPlayerWeapon(playerid);
native GetPlayerState(playerid);
native GetPlayerVehicleID(playerid);
native SetPlayerCheckpoint(playerid, Float:x, Float:y, Float:z, Float:size);
native DisablePlayerCheckpoint(playerid);
native SetPlayerRaceCheckpoint(playerid, type, Float:x, Float:y, Float:z, Float:nextx, Float:nexty, Float:nextz, Float:size);
native SetPlayerMapIcon(playerid, iconid, Float:x, Float:y, Float:z, markertype, colour, style);
native CreatePickup(model, type, Float:x, Float:y, Float:z, virtualworld);
native DestroyPickup(pickup);
native Create3DTextLabel(const text[], color, Float:x, Float:y, Float:z, Float:drawdistance, virtualworld, testLOS);
native Delete3DTextLabel(id);
native GangZoneCreate(Float:minx, Float:miny, Float:maxx, Float:maxy);
native GangZoneShowForPlayer(playerid, zone, color);
native SetWeather(weatherid);
native SetWorldTime(hour);
native SetTimer(const funcname[], interval, repeating);
native TextDrawCreate(Float:x, Float:y, const text[]);
native TextDrawLetterSize(td, Float:x, Float:y);
native TextDrawTextSize(td, Float:x, Float:y);
native TextDrawColor(td, color);
native TextDrawAlignment(td, alignment);
native TextDrawSetOutline(td, size);
native TextDrawSetShadow(td, size);
native TextDrawUseBox(td, use);
native TextDrawBoxColor(td, color);
native TextDrawFont(td, font);
native TextDrawShowForPlayer(playerid, td);
native TextDrawHideForPlayer(playerid, td);
native CreatePlayerTextDraw(playerid, Float:x, Float:y, const text[]);
native PlayerTextDrawLetterSize(playerid, td, Float:x, Float:y);
native PlayerTextDrawTextSize(playerid, td, Float:x, Float:y);
native PlayerTextDrawColor(playerid, td, color);
native PlayerTextDrawAlignment(playerid, td, alignment);
native PlayerTextDrawSetOutline(playerid, td, size);
native PlayerTextDrawUseBox(playerid, td, use);
native PlayerTextDrawBoxColor(playerid, td, color);
native PlayerTextDrawFont(playerid, td, font);
native PlayerTextDrawShow(playerid, td);
native PlayerTextDrawHide(playerid, td);
native CreateActor(skin, Float:x, Float:y, Float:z, Float:angle);
native SetActorVirtualWorld(actorid, vworld);
native strcmp(const string1[], const string2[], bool:ignorecase = false, length = cellmax);
native strlen(const string[]);
native TogglePlayerControllable(playerid, bool:toggle);
native TogglePlayerSpectating(playerid, bool:toggle);
native GetPlayerPos(playerid, &Float:x, &Float:y, &Float:z);
native GetVehicleVelocity(vehicleid, &Float:x, &Float:y, &Float:z);
native PlayerSpectatePlayer(playerid, targetplayerid, mode = 0);
native floatround(Float:value, method = 1);
native Float:floatsqroot(Float:value);
forward OnDialogResponse(playerid, dialogid, response, listitem, inputtext[]);
forward OnPlayerConnect(playerid);
forward OnPlayerSpawn(playerid);
forward OnPlayerPickUpPickup(playerid, pickupid);
forward OnPlayerCommandText(playerid, cmdtext[]);
forward OnPlayerStateChange(playerid, newstate, oldstate);
forward OnPlayerDeath(playerid, killerid, reason);
forward OnPlayerUpdate(playerid);
