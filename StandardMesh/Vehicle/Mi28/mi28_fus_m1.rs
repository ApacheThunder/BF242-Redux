subshader "mi28_fus_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	transparent false;
	twosided true;
	envmap true;
	texture "texture/Vehicle/MI28/MI28";

}

subshader "mi28_fus_m1_Material1" "StandardMesh/Default"
{
        lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 0.9 0.9 0.9;
	twosided true;
        transparent true;
        depthwrite false;
        envmap true;
	texture "texture/Vehicle/MI28/MI28_Win";
}

