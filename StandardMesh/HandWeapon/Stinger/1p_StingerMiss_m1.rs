subshader "1p_StingerMiss_m1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.157 0.157 0.157;
	materialSpecularPower 13;
	materialDiffuse 1 1 1;
	envmap true;
	texture "texture/Handweapon/Stinger/stinger_miss";
}

subshader "1p_StingerMiss_m1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialSpecular 0.157 0.157 0.157;
	materialSpecularPower 12.5;
	materialDiffuse 1 1 1;
	transparent true;
	twosided true;
	depthWrite false;
	alphaTestRef 0.67;
	envmap true;
	texture "texture/Handweapon/Stinger/stinger_miss";
}

