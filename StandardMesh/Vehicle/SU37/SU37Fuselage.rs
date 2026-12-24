subshader "SU37Fuselage_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	twosided true;
	envmap true;
	texture "texture/vehicle/SU37/SU37_Main";
}

subshader "SU37Fuselage_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 0.5;
	transparent true;
	twosided true;
	envmap true;
	texture "texture/vehicle/SU37/SU37canopyalpha";
}

subshader "SU37Fuselage_Material2" "StandardMesh/Default"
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

subshader "SU37Fuselage_Material3" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	twosided true;
	texture "texture/vehicle/SU37/MBMK16ejectionseat";
}

subshader "SU37Fuselage_Material4" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	twosided true;
	envmap true;
	texture "texture/vehicle/SU37/SU37cockpit";
}

