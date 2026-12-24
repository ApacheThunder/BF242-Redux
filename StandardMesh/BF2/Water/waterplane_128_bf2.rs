subshader "waterplane_128_bf2_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.5 0.5 0.5;
	materialSpecular 0.6 0.6 0.6;
	materialSpecularPower 1;
	texture "Mods/BF2/Movies/Texture/watertemp";
	transparent true;
	blendSrc sourceColor;
	blendDest destColor;
	envmap true;
	twosided true;
	depthwrite false;
}

