subshader "ka25_lower_rotors_blur_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588235 0.588235 0.588235;
	texture "texture/Vehicle/KA25/KA25";
}

subshader "ka25_lower_rotors_blur_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	texture "texture/Vehicle/KA25/ka25_blur";
}

