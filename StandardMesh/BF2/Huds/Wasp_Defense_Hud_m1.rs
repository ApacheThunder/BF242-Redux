subshader "wasp_defense_hud_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.5 0.5 0.5;
	texture "texture/BF2/Weapons/wasp_defence_cockpit_c";
}

subshader "wasp_defense_hud_m1_Material1" "StandardMesh/Default"
{
	lighting false;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	texture "texture/BF2/Weapons/wasp_defence_crosshair";
	transparent true;
	depthwrite false;
	blendDest One;
}