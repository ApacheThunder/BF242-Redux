subshader "Rafale_fuselage_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	envmap true;
	texture "texture/vehicle/EF2000/EF2000main";
}

subshader "Rafale_fuselage_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	twosided true;
	envmap true;
	texture "texture/vehicle/EF2000/cockpit_low";
}

subshader "Rafale_fuselage_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 0.5;
	transparent true;
	envmap true;
	texture "texture/vehicle/EF2000/EF2000alpha";
}

subshader "Rafale_fuselage_Material3" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	twosided true;
	texture "texture/vehicle/EF2000/MBMK16ejectionseat";
}

subshader "Rafale_fuselage_Material4" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	blendSrc sourceAlpha;
	blendDest one;
	alphaTestRef 0.7;
	texture "texture/vehicle/EF2000/hud";
}

