// ============================================================
//  SanForge generated gamemode
//  Project: Golden Slice
//  Target : open.mp (primary target)
//  Server : open.mp v1.6.7.3218
//  Deterministic output. Change the project in SanForge so undo and
//  history stay in sync, then regenerate.
// ============================================================

#include <open.mp>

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
    CreateObject(615, 1516.5000, -1168.2500, 23.0700, 0.0000, 0.0000, 15.0000, 300.0000); // Vinewood Tree (open.mp draw distance)
    CreateObject(2395, 1666.8800, -1173.1500, 26.6400, 0.0000, 0.0000, 0.0000, 300.0000); // Sports Wall (open.mp draw distance)

    // ----- Vehicles (2) -----
    CreateVehicle(411, 1620.0000, -1032.5000, 42.6200, 45.0000, 1, 1, 60000); // Infernus
    CreateVehicle(416, 1584.0000, -1059.0000, 23.0000, 90.0000, 3, 1, 60000); // Ambulance

    // ----- Player classes / spawns (1) -----
    AddPlayerClass(0, 1751.1000, -2106.4500, 13.5500, 180.0000); // CJ Spawn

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
