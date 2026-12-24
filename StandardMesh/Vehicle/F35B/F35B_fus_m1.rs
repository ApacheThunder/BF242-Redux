subshader "F35B_fus_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.29 0.29 0.29;
	materialSpecularPower 13;
	materialDiffuse 1 1 1;
	envmap true;
	texture "texture/Vehicle/F35B/F35B";
}

subshader "F35B_fus_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.29 0.29 0.29;
	materialSpecularPower 13;
	materialDiffuse 1 1 1;
	transparent true;
	twosided true;
	depthWrite false;
	alphaTestRef 0.7;
	envmap true;
	texture "texture/Vehicle/F35B/F35B";
}

subshader "F35B_fus_m1_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.28 0.28 0.28;
	materialSpecularPower 12;
	materialDiffuse 1 1 1;
	texture "texture/Vehicle/F35B/F35B";
}

