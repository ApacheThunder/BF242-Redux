subshader "mi28_dash_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588235 0.588235 0.588235;
	transparent true;
	twosided true;
	texture "texture/Vehicle/mi28/mi28_dash";
}

subshader "mi28_dash_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 0.588235 0.588235 0.588235;
	transparent true;
	depthwrite false;
	twosided true;
	texture "texture/Vehicle/mi28/mi28_dash";
}

