subshader "SemiCab_Body_M1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	texture "texture/xpak2_semi_01_c";
}

subshader "SemiCab_Body_M1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	envmap true;
	texture "texture/xpak2_semi_windows";
}

