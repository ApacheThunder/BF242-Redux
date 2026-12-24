subshader "w_remotebrowning_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	twosided true;
	texture "texture/Weapon/Browning/Brwn_Main";
}

subshader "w_remotebrowning_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	twosided true;
	texture "texture/Weapon/Browning/Brwn_Mnt_T";
}

subshader "w_remotebrowning_m1_Material4" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	sortedblend true;
	texture "texture/Weapon/Browning/Brwn_Main";
}

