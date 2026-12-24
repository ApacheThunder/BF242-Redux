subshader "mi28_Prop_blur_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588235 0.588235 0.588235;
	transparent true;
	depthwrite false;
	twosided true;
	texture "texture/Vehicle/mi28/mi28_Rotor_Blur";
}

subshader "mi28_Prop_blur_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1.0 1.0 1.0;
	transparent true;
	twosided true;
	texture "texture/Vehicle/mi28/mi28stuffalpha";
}

