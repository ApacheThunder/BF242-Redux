subshader "A10_Fus_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 0.588235 0.588235 0.588235;
	lightingSpecular false;
	texture "texture/Vehicle/A10/A10_Body2";
}
subshader "A10_Fus_Material1" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular True;
	TwoSided true;
	Transparent true;
	EVNMap True;
	depthwrite false;
	texture "texture/Vehicle/SU-25/SU-25_Glass";
}
