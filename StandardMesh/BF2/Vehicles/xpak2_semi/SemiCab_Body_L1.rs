subshader "SemiCab_Body_L1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/xpak2_semi_01_c";
}

subshader "SemiCab_Body_L1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/xpak2_semi_windows";
	transparent true;
	depthwrite false;
}

