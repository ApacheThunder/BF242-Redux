subshader "main_rotor_blur_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	envmap true;
	texture "texture/Vehicle/AH1/cob_fus";
}

subshader "main_rotor_blur_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	texture "texture/Vehicle/AH1/blur";
}

