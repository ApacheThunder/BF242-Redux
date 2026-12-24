subshader "Us1face_Material31" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	twosided true;
	texture "texture/soldier/delta_helmet";
}

subshader "Us1face_Material32" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.666667 0.811765 0.878431;
	materialSpecularPower 40;
	twosided true;
	transparent true;
	depthwrite false;
	envmap true;
	texture "texture/soldier/delta_helmet";
}

