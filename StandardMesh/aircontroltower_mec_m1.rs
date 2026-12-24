subshader "aircontroltower_mec_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	texture "texture/aircontroltower_mec_c";
}

subshader "aircontroltower_mec_m1_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588 0.588 0.588;
	twosided true;
	transparent true;
	texture "texture/mec_vehicleglass_c";
}

