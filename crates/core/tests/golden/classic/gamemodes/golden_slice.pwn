// ============================================================
//  SanForge generated gamemode
//  Project: Golden Slice
//  Target : SA-MP classic (compatibility layer)
//  Server : SA-MP 0.3.7 classic
//  Deterministic output. Change the project in SanForge so undo and
//  history stay in sync, then regenerate.
// ============================================================

#include <a_samp>

#define SF_GAMEMODE_NAME "Golden Slice"
#define SF_OBJECT_COUNT 2
#define SF_VEHICLE_COUNT 2
#define SF_CLASS_COUNT 1

// ============================================================
//  Callbacks
// ============================================================

public OnGameModeInit()
{
    SetGameModeText(SF_GAMEMODE_NAME);

    // ----- Objects (2) -----
    CreateObject(615, 1516.5000, -1168.2500, 23.0700, 0.0000, 0.0000, 15.0000); // Vinewood Tree
    CreateObject(2395, 1666.8800, -1173.1500, 26.6400, 0.0000, 0.0000, 0.0000); // Sports Wall

    // ----- Vehicles (2) -----
    AddStaticVehicleEx(411, 1620.0000, -1032.5000, 42.6200, 45.0000, 1, 1, 60000); // Infernus (classic fallback)
    AddStaticVehicleEx(416, 1584.0000, -1059.0000, 23.0000, 90.0000, 3, 1, 60000); // Ambulance (classic fallback)

    // ----- Player classes / spawns (1) -----
    AddPlayerClass(0, 1751.1000, -2106.4500, 13.5500, 180.0000, 0, 0, 0, 0, 0, 0); // CJ Spawn

    print("[SanForge] gamemode initialized");
    return 1;
}

public OnGameModeExit()
{
    return 1;
}

main()
{
    print("[SanForge] gamemode starting");
}
// gamemode: golden_slice
