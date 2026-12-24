subshader "F35B_fan_Material0" "StandardMesh/Default"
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

